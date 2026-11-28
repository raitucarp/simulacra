//! Reading a `generateContent` reply: the first returned image, or why there is none (the
//! prompt's block reason, the candidate's finish reason, or the text the model sent instead).

use base64::Engine;
use serde_json::Value;

/// What a reply holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Image { mime: String, bytes: Vec<u8>, usage: Value },
    NoImage { reason: String, usage: Value },
}

/// The first inline image of the first candidate: `(mime, base64 data)`.
fn first_image(reply: &Value) -> Option<(String, String)> {
    let parts = reply.pointer("/candidates/0/content/parts")?.as_array()?;
    parts.iter().find_map(|part| {
        let data = part.get("inlineData").or_else(|| part.get("inline_data"))?;
        let mime = data.get("mimeType").or_else(|| data.get("mime_type")).and_then(Value::as_str).unwrap_or("image/png");
        Some((mime.to_string(), data.get("data")?.as_str()?.to_string()))
    })
}

/// Why a reply has no image.
fn reason(reply: &Value) -> String {
    let text = |pointer: &str| reply.pointer(pointer).and_then(Value::as_str).map(str::to_string);
    let mut said = Vec::new();
    if let Some(block) = text("/promptFeedback/blockReason") {
        said.push(format!("blocked: {block}{}", text("/promptFeedback/blockReasonMessage").map(|m| format!(" ({m})")).unwrap_or_default()));
    }
    if let Some(finish) = text("/candidates/0/finishReason") {
        said.push(format!("finishReason {finish}{}", text("/candidates/0/finishMessage").map(|m| format!(" ({m})")).unwrap_or_default()));
    }
    let parts = reply.pointer("/candidates/0/content/parts").and_then(Value::as_array).cloned().unwrap_or_default();
    let texts: Vec<&str> = parts.iter().filter_map(|p| p.get("text").and_then(Value::as_str)).collect();
    if !texts.is_empty() {
        said.push(format!("text: {}", texts.join(" ").chars().take(400).collect::<String>()));
    }
    if said.is_empty() {
        said.push("no candidates in the reply".into());
    }
    said.join("; ")
}

/// The image of `reply`, or why there is none.
pub fn parse(reply: &Value) -> Result<Reply, String> {
    let usage = reply.get("usageMetadata").cloned().unwrap_or(Value::Null);
    match first_image(reply) {
        Some((mime, data)) => {
            let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(|e| format!("the returned image is not base64: {e}"))?;
            Ok(Reply::Image { mime, bytes, usage })
        }
        None => Ok(Reply::NoImage { reason: reason(reply), usage }),
    }
}

/// The file extension of an image MIME type.
pub fn ext_of(mime: &str) -> &str {
    match mime {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/png" => "png",
        other => other.rsplit('/').next().filter(|ext| !ext.is_empty() && ext.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or("png"),
    }
}
