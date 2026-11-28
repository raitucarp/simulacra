//! Keeping captured frames and serving them: encoding on the blocking pool, inline base64,
//! lookups and pixel comparisons.

use super::{snapshot_url, Dispatcher};
use crate::devapi::capture::{cropped, encode_png, sha256_hex, Capture};
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::events;
use crate::devapi::params::Params;
use crate::devapi::store::Stored;
use base64::Engine;
use jiff::Timestamp;
use serde_json::{json, Value};

impl Dispatcher {
    /// Encodes `capture` (off the UI thread), keeps it and returns its metadata.
    pub(super) async fn keep(&self, capture: Capture, window: &str, inline: bool) -> DevResult<Value> {
        let Capture { meta, .. } = &capture;
        let mut meta = meta.clone();
        let image = tokio::task::spawn_blocking(move || cropped(&capture)).await.map_err(|err| DevError::internal(err.to_string()))?;
        let (width, height) = image.dimensions();
        let png = tokio::task::spawn_blocking(move || encode_png(&image)).await.map_err(|err| DevError::internal(err.to_string()))??;
        let facts = json!({
            "window": window, "width": width, "height": height, "sha256": sha256_hex(&png),
            "bytes": png.len(), "createdAt": Timestamp::now().to_string(),
        });
        merge(&mut meta, facts);
        let stored = self.snapshots.insert(meta, png, snapshot_url);
        let meta = stored.meta.clone();
        events::emit("snapshot", json!({ "id": stored.id, "target": meta.get("target") }));
        Ok(with_data(meta, &stored, inline))
    }

    /// `snapshot.get`.
    pub(super) fn snapshot_get(&self, params: &Params) -> DevResult<Value> {
        let stored = self.stored(params.req_str("id")?)?;
        Ok(with_data(stored.meta.clone(), &stored, params.bool("inline").unwrap_or(false)))
    }

    /// `snapshot.compare`: pixels of two kept snapshots.
    pub(super) fn snapshot_compare(&self, params: &Params) -> DevResult<Value> {
        let (a, b) = (self.stored(params.req_str("a")?)?, self.stored(params.req_str("b")?)?);
        let (a, b) = (decode(&a)?, decode(&b)?);
        let tolerance = params.i64("tolerance").unwrap_or(0).clamp(0, 255) as u8;
        if a.dimensions() != b.dimensions() {
            return Ok(json!({ "equal": false, "sameSize": false, "a": [a.width(), a.height()], "b": [b.width(), b.height()] }));
        }
        let mut different = 0u64;
        let mut max_delta = 0u8;
        for (pa, pb) in a.pixels().zip(b.pixels()) {
            let delta = pa.0.iter().zip(pb.0.iter()).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
            max_delta = max_delta.max(delta);
            different += u64::from(delta > tolerance);
        }
        let total = u64::from(a.width()) * u64::from(a.height());
        let ratio = if total == 0 { 0.0 } else { different as f64 / total as f64 };
        Ok(json!({ "equal": different == 0, "sameSize": true, "differentPixels": different, "ratio": ratio, "maxDelta": max_delta }))
    }

    /// The kept snapshot `id`.
    pub fn stored(&self, id: &str) -> DevResult<std::sync::Arc<Stored>> {
        self.snapshots.get(id).ok_or_else(|| DevError::not_found(format!("no snapshot `{id}` (snapshots are kept in memory, the oldest are dropped)")))
    }
}

/// `meta` with the PNG as base64 in `data` when asked for.
fn with_data(mut meta: Value, stored: &Stored, inline: bool) -> Value {
    if inline {
        meta["data"] = Value::from(base64::engine::general_purpose::STANDARD.encode(&stored.png));
    }
    meta
}

fn decode(stored: &Stored) -> DevResult<image::RgbaImage> {
    image::load_from_memory(&stored.png).map(|image| image.to_rgba8()).map_err(|err| DevError::internal(err.to_string()))
}

/// Copies the keys of `extra` into `meta` (an object).
fn merge(meta: &mut Value, extra: Value) {
    if !meta.is_object() {
        *meta = json!({});
    }
    if let (Some(meta), Value::Object(extra)) = (meta.as_object_mut(), extra) {
        meta.extend(extra);
    }
}
