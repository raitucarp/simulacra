//! The `generateContent` request: the anchor, the reference and the prompt, in that order, and
//! the image settings (aspect ratio and size).

use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;

/// The API's base address.
pub const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";
/// The header carrying the API key.
pub const KEY_HEADER: &str = "x-goog-api-key";
/// Ask for an image only; [`IMAGE_AND_TEXT`] when a model rejects that.
pub const IMAGE_ONLY: [&str; 1] = ["IMAGE"];
pub const IMAGE_AND_TEXT: [&str; 2] = ["TEXT", "IMAGE"];

/// The endpoint of `model`.
pub fn endpoint(model: &str) -> String {
    format!("{API_BASE}/{model}:generateContent")
}

/// The MIME type of an image file, by its extension.
pub fn mime_of(path: &Path) -> &'static str {
    match path.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "image/png",
    }
}

/// An inline image part.
fn image_part(mime: &str, bytes: &[u8]) -> Value {
    json!({ "inline_data": { "mime_type": mime, "data": base64::engine::general_purpose::STANDARD.encode(bytes) } })
}

/// The request body: `anchor` and `reference` as `(mime, bytes)`, then `prompt`.
pub fn body(anchor: (&str, &[u8]), reference: (&str, &[u8]), prompt: &str, aspect: &str, size: &str, modalities: &[&str]) -> Value {
    json!({
        "contents": [{ "role": "user", "parts": [image_part(anchor.0, anchor.1), image_part(reference.0, reference.1), { "text": prompt }] }],
        "generationConfig": { "responseModalities": modalities, "imageConfig": { "aspectRatio": aspect, "imageSize": size } }
    })
}

/// `body` with every image's data replaced by its length (for a dry run).
pub fn elided(body: &Value) -> Value {
    let mut out = body.clone();
    if let Some(parts) = out.pointer_mut("/contents/0/parts").and_then(Value::as_array_mut) {
        for part in parts.iter_mut() {
            if let Some(data) = part.pointer_mut("/inline_data/data") {
                let length = data.as_str().map_or(0, str::len);
                *data = Value::String(format!("<{length} characters of base64 elided>"));
            }
        }
    }
    out
}
