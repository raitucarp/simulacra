//! The HTTP side of batch mode: uploading the JSONL input through the Files API (a resumable
//! upload in one piece), creating the batch, reading it and downloading its responses file.
//! The key travels only in the `x-goog-api-key` header, and every error text has it redacted.

use super::client::{redact, Gemini};
use super::request::KEY_HEADER;
use serde_json::{json, Value};

/// The API's host.
pub const ROOT: &str = "https://generativelanguage.googleapis.com";
/// The header the upload address comes back in.
const UPLOAD_URL: &str = "x-goog-upload-url";

/// What one call returned: the status, the upload address header (if any) and the body.
struct Answer {
    status: u16,
    upload_url: Option<String>,
    text: String,
}

impl Gemini {
    /// Sends `request` with the key; the answer, or the error (redacted).
    fn send(&self, request: reqwest::RequestBuilder) -> Result<Answer, String> {
        let outcome = self.runtime.block_on(async {
            let response = request.header(KEY_HEADER, &self.key).send().await?;
            let status = response.status().as_u16();
            let upload_url = response.headers().get(UPLOAD_URL).and_then(|v| v.to_str().ok()).map(str::to_string);
            Ok::<_, reqwest::Error>(Answer { status, upload_url, text: response.text().await? })
        });
        outcome.map_err(|e| redact(&format!("request failed: {e}"), &self.key))
    }

    /// `answer`'s body, or an error naming `what` when the status is not a success.
    fn ok(&self, answer: Answer, what: &str) -> Result<Answer, String> {
        if (200..300).contains(&answer.status) {
            return Ok(answer);
        }
        let shown: String = answer.text.chars().take(600).collect();
        Err(redact(&format!("{what}: HTTP {}: {shown}", answer.status), &self.key))
    }

    /// `answer`'s body as JSON.
    fn json(&self, answer: &Answer, what: &str) -> Result<Value, String> {
        serde_json::from_str(&answer.text).map_err(|e| redact(&format!("{what}: unreadable reply: {e}"), &self.key))
    }

    /// Uploads `bytes` as a JSONL file named `display`; its name, `files/…`.
    pub fn upload(&self, bytes: Vec<u8>, display: &str) -> Result<String, String> {
        let start = self
            .http
            .post(format!("{ROOT}/upload/v1beta/files"))
            .header("X-Goog-Upload-Protocol", "resumable")
            .header("X-Goog-Upload-Command", "start")
            .header("X-Goog-Upload-Header-Content-Length", bytes.len().to_string())
            .header("X-Goog-Upload-Header-Content-Type", "application/jsonl")
            .header("content-type", "application/json")
            .body(json!({ "file": { "display_name": display } }).to_string());
        let started = self.ok(self.send(start)?, "starting the upload")?;
        let url = started.upload_url.ok_or("starting the upload: no upload address came back")?;
        let length = bytes.len().to_string();
        let finish = self.http.post(url).header("content-length", length).header("X-Goog-Upload-Offset", "0").header("X-Goog-Upload-Command", "upload, finalize").body(bytes);
        let finished = self.ok(self.send(finish)?, "uploading")?;
        let file = self.json(&finished, "uploading")?;
        file.pointer("/file/name").and_then(Value::as_str).map(str::to_string).ok_or_else(|| "uploading: the reply names no file".into())
    }

    /// Creates a batch of `model` over the uploaded `file`; its name, `batches/…`.
    pub fn create_batch(&self, model: &str, file: &str, display: &str) -> Result<String, String> {
        let body = json!({ "batch": { "display_name": display, "input_config": { "file_name": file } } });
        let request = self.http.post(format!("{ROOT}/v1beta/models/{model}:batchGenerateContent")).header("content-type", "application/json").body(body.to_string());
        let created = self.ok(self.send(request)?, "creating the batch")?;
        let reply = self.json(&created, "creating the batch")?;
        reply.get("name").and_then(Value::as_str).map(str::to_string).ok_or_else(|| "creating the batch: the reply names no batch".into())
    }

    /// The batch `name` as the API describes it now.
    pub fn batch(&self, name: &str) -> Result<Value, String> {
        let answer = self.ok(self.send(self.http.get(format!("{ROOT}/v1beta/{name}")))?, "reading the batch")?;
        self.json(&answer, "reading the batch")
    }

    /// The text of the responses file `file`.
    pub fn download(&self, file: &str) -> Result<String, String> {
        let request = self.http.get(format!("{ROOT}/download/v1beta/{file}:download?alt=media"));
        Ok(self.ok(self.send(request)?, "downloading the results")?.text)
    }
}
