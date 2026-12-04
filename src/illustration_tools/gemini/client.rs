//! The HTTP side: one `generateContent` call with the key in the `x-goog-api-key` header. The
//! key comes only from `GEMINI_API_KEY` and is never printed, logged or stored; every error text
//! has it redacted.

use super::request::{endpoint, IMAGE_AND_TEXT, IMAGE_ONLY, KEY_HEADER};
use crate::agent::llm::redact_secrets;
use serde_json::Value;
use std::time::Duration;

/// The environment variable holding the key.
pub const KEY_ENV: &str = "GEMINI_API_KEY";
/// How long one generation may take.
const TIMEOUT: Duration = Duration::from_secs(300);

/// A client for one model (deliberately without `Debug`: it holds the key).
pub struct Gemini {
    pub(super) key: String,
    model: String,
    pub(super) http: reqwest::Client,
    pub(super) runtime: tokio::runtime::Runtime,
    /// The response modalities that work with this model (image only, until it is rejected).
    modalities: &'static [&'static str],
}

/// `text` with `secret` (and any `key=` query value) redacted.
pub fn redact(text: &str, secret: &str) -> String {
    redact_secrets(text, &[secret.to_string()])
}

/// Whether an HTTP 400 says the image-only modality is not supported.
fn rejects_image_only(status: u16, body: &str) -> bool {
    status == 400 && body.to_lowercase().contains("modalit")
}

impl Gemini {
    /// A client with the key from [`KEY_ENV`].
    pub fn from_env(model: &str) -> Result<Gemini, String> {
        Gemini::with_timeout(model, TIMEOUT)
    }

    /// A client with the key from [`KEY_ENV`] whose every request may take up to `timeout`.
    pub fn with_timeout(model: &str, timeout: Duration) -> Result<Gemini, String> {
        let key = std::env::var(KEY_ENV).ok().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).ok_or_else(|| format!("set {KEY_ENV} to your Gemini API key"))?;
        let http = reqwest::Client::builder().timeout(timeout).build().map_err(|e| redact(&e.to_string(), &key))?;
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
        Ok(Gemini { key, model: model.to_string(), http, runtime, modalities: &IMAGE_ONLY })
    }

    /// POSTs `body`; the status and the reply text (redacted when it is an error).
    fn post(&self, body: &Value) -> Result<(u16, String), String> {
        let request = self.http.post(endpoint(&self.model)).header(KEY_HEADER, &self.key).header("content-type", "application/json").body(body.to_string());
        let outcome = self.runtime.block_on(async {
            let response = request.send().await?;
            let status = response.status().as_u16();
            Ok::<_, reqwest::Error>((status, response.text().await?))
        });
        outcome.map_err(|e| redact(&format!("request failed: {e}"), &self.key))
    }

    /// Generates with the body `build` makes for the working modalities; the parsed reply.
    /// Falls back once to text and image when the model rejects image only.
    pub fn generate(&mut self, build: impl Fn(&[&str]) -> Value) -> Result<Value, String> {
        let (mut status, mut text) = self.post(&build(self.modalities))?;
        if self.modalities == IMAGE_ONLY && rejects_image_only(status, &text) {
            self.modalities = &IMAGE_AND_TEXT;
            (status, text) = self.post(&build(self.modalities))?;
        }
        if !(200..300).contains(&status) {
            let shown: String = text.chars().take(600).collect();
            return Err(redact(&format!("HTTP {status}: {shown}"), &self.key));
        }
        serde_json::from_str(&text).map_err(|e| redact(&format!("unreadable reply: {e}"), &self.key))
    }
}
