//! Running one shot: the data set, the window, the theme, then its steps, waiting for the
//! interface to settle after each.

use super::dump::slim;
use super::imaging::{changed_area, cropped, decode, Area};
use super::shot::Shot;
use super::step::{step, Frame, Picture, Step};
use super::NOW;
use crate::devapi::client::{DevApi, Result};
use base64::Engine;
use image::RgbaImage;
use serde_json::{json, Map, Value};
use std::time::Duration;

/// After an action the interface must hold still this long, within the longest wait.
const QUIET_MS: u64 = 200;
const SETTLE_MS: u64 = 4000;
/// The id of every open menu.
const MENU: &str = "popup-menu";
/// Where the pointer rests before a shot (the title bar's empty middle).
const REST: (f64, f64) = (700.0, 4.0);

/// A picture taken.
pub struct Taken {
    pub id: String,
    pub image: RgbaImage,
    /// What is in it, for the golden comparison.
    pub dump: Value,
}

/// Runs `shot` in `theme`, handing every picture to `keep`.
pub async fn take(api: &DevApi, shot: &Shot, theme: &str, keep: &mut dyn FnMut(Taken) -> Result<()>) -> Result<()> {
    prepare(api, shot, theme).await?;
    let mut mark: Option<RgbaImage> = None;
    for (index, action) in shot.actions.iter().enumerate() {
        let place = |err: String| format!("action {} ({}): {err}", index + 1, action.verb);
        match step(action).map_err(place)? {
            Step::Call(spec, params) => {
                let mut params = params.0;
                super::files::resolve(spec.name, &mut params);
                api.rpc(spec.name, Value::Object(params)).await.map_err(|err| place(err.to_string()))?;
                settle(api).await?;
            }
            Step::Mark => mark = Some(window(api).await?),
            Step::Pause(ms) => tokio::time::sleep(Duration::from_millis(ms)).await,
            Step::Picture(picture) => keep(shoot(api, &picture, mark.as_ref()).await.map_err(|err| place(err.to_string()))?)?,
        }
    }
    Ok(())
}

/// The shot's data, window size and theme, with nothing under the pointer.
async fn prepare(api: &DevApi, shot: &Shot, theme: &str) -> Result<()> {
    api.rpc("fixtures.load", json!({ "name": shot.fixture(), "now": NOW })).await?;
    let (width, height) = shot.window();
    let viewport = api.rpc("windows.get", json!({})).await?["viewport"].clone();
    if viewport["width"].as_f64() != Some(width) || viewport["height"].as_f64() != Some(height) {
        api.rpc("windows.resize", json!({ "width": width, "height": height })).await?;
    }
    api.rpc("appearance.set", json!({ "mode": theme, "reducedMotion": true })).await?;
    api.rpc("input.hover", json!({ "x": REST.0, "y": REST.1 })).await?;
    settle(api).await
}

async fn settle(api: &DevApi) -> Result<()> {
    api.rpc("wait.idle", json!({ "quietMs": QUIET_MS, "timeoutMs": SETTLE_MS })).await.map(|_| ())
}

/// A capture through `method`.
async fn capture(api: &DevApi, method: &str, mut params: Map<String, Value>) -> Result<(RgbaImage, f64)> {
    params.insert("inline".into(), Value::Bool(true));
    let reply = api.rpc(method, Value::Object(params)).await?;
    let data = reply["data"].as_str().ok_or("the snapshot has no data")?;
    let image = decode(&base64::engine::general_purpose::STANDARD.decode(data)?)?;
    Ok((image, reply["scaleFactor"].as_f64().unwrap_or(1.0)))
}

async fn window(api: &DevApi) -> Result<RgbaImage> {
    Ok(capture(api, "snapshot.window", Map::new()).await?.0)
}

async fn shoot(api: &DevApi, picture: &Picture, mark: Option<&RgbaImage>) -> Result<Taken> {
    let (image, scale) = match &picture.frame {
        Frame::Window => capture(api, "snapshot.window", Map::new()).await?,
        Frame::Element(query) => {
            let mut params = query.clone();
            params.insert("padding".into(), json!(picture.padding));
            capture(api, "snapshot.element", params).await?
        }
        Frame::Region(area) => region(api, *area).await?,
        Frame::Menu => region(api, padded(menus(api).await?, picture.padding)).await?,
        Frame::Change => {
            let (after, scale) = capture(api, "snapshot.window", Map::new()).await?;
            let before = mark.ok_or("no `mark` before")?;
            let area = changed_area(before, &after, (picture.padding * scale) as u32).ok_or("nothing changed since the mark")?;
            (cropped(&after, area), scale)
        }
    };
    let image = trimmed(image, picture.crop.map(|edge| (edge * scale) as u32))?;
    Ok(Taken { id: picture.id.clone(), image, dump: dump(api, picture).await? })
}

/// A capture of `[x, y, width, height]` in logical pixels.
async fn region(api: &DevApi, [x, y, width, height]: [f64; 4]) -> Result<(RgbaImage, f64)> {
    let params = json!({ "x": x, "y": y, "width": width, "height": height });
    capture(api, "snapshot.region", params.as_object().cloned().unwrap_or_default()).await
}

/// `area` with `padding` around it, inside the window's left and top edges.
fn padded([x, y, width, height]: [f64; 4], padding: f64) -> [f64; 4] {
    let (left, top) = ((x - padding).max(0.0), (y - padding).max(0.0));
    [left, top, x + width + padding - left, y + height + padding - top]
}

/// The area every open menu covers.
async fn menus(api: &DevApi) -> Result<[f64; 4]> {
    let found = api.rpc("ui.find", json!({ "id": MENU, "visibleOnly": true })).await?;
    let side = |menu: &Value, key: &str| menu["bounds"][key].as_f64().unwrap_or_default();
    let areas = found.as_array().into_iter().flatten().map(|menu| (side(menu, "x"), side(menu, "y"), side(menu, "x") + side(menu, "width"), side(menu, "y") + side(menu, "height")));
    let (left, top, right, bottom) = areas.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).ok_or("no menu is open")?;
    Ok([left, top, right - left, bottom - top])
}

/// `image` without its `[left, top, right, bottom]` edges.
fn trimmed(image: RgbaImage, [left, top, right, bottom]: [u32; 4]) -> Result<RgbaImage> {
    if left + top + right + bottom == 0 {
        return Ok(image);
    }
    let width = image.width().checked_sub(left + right).filter(|width| *width > 0).ok_or("the crop leaves nothing")?;
    let height = image.height().checked_sub(top + bottom).filter(|height| *height > 0).ok_or("the crop leaves nothing")?;
    Ok(cropped(&image, Area { x: left, y: top, width, height }))
}

/// The semantic dump of what the picture shows (the whole window, or its element).
async fn dump(api: &DevApi, picture: &Picture) -> Result<Value> {
    let root = match &picture.frame {
        Frame::Element(query) => query.get("target").cloned(),
        _ => None,
    };
    let params = root.map_or_else(|| json!({}), |root| json!({ "root": root }));
    let dump = match api.rpc("ui.dump", params).await {
        Ok(dump) => dump,
        // A target that needs an index cannot be a root.
        Err(_) => api.rpc("ui.dump", json!({})).await?,
    };
    Ok(slim(&dump, picture.frame == Frame::Menu))
}
