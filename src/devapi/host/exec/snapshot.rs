//! `snapshot.*` on the UI thread: an optional wait, a fresh frame, the GPU readback of the window
//! (`Window::render_to_image`) and the crop of an element or region. Encoding happens later,
//! off this thread.

use super::collect::collect;
use super::wait;
use super::window::{bounds_json, render_frame, with_window};
use crate::devapi::capture::{device_rect, Capture, LogicalRect};
use crate::devapi::dispatch::Outcome;
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::params::Params;
use crate::devapi::uitree::{resolve_one, ElementQuery};
use gpui_kit::{App, AsyncApp, Window};
use serde_json::json;

pub async fn run(name: &str, params: &Params, cx: &mut AsyncApp) -> DevResult<Outcome> {
    match params.str("wait") {
        Some("idle") => {
            wait::idle(params, cx).await?;
        }
        Some("frame") => {
            wait::frames(params, cx).await?;
        }
        Some(other) => return Err(DevError::invalid_params(format!("`wait` is idle or frame, not `{other}`"))),
        None => {}
    }
    let capture = cx.update(|cx| with_window(params.window(), cx, |window, cx| capture(name, params, window, cx)))?;
    Ok(Outcome { value: serde_json::Value::Null, capture: Some(capture) })
}

fn capture(name: &str, params: &Params, window: &mut Window, cx: &mut App) -> DevResult<Capture> {
    render_frame(window, cx);
    let scale = f64::from(window.scale_factor());
    let (target, area) = match name {
        "snapshot.window" => {
            let size = window.viewport_size();
            ("window".to_string(), LogicalRect { x: 0.0, y: 0.0, width: f64::from(f32::from(size.width)), height: f64::from(f32::from(size.height)) })
        }
        "snapshot.element" => {
            let nodes = collect(window);
            let node = resolve_one(&nodes, &ElementQuery::from_params(params))?;
            let (x, y, width, height) = node.bounds;
            (format!("element:{}", node.path()), LogicalRect { x, y, width, height })
        }
        _ => ("region".to_string(), LogicalRect { x: params.req_f64("x")?, y: params.req_f64("y")?, width: params.req_f64("width")?, height: params.req_f64("height")? }),
    };
    let image = window.render_to_image().map_err(|err| DevError::new(ErrorKind::Unsupported, format!("this platform cannot capture windows: {err}")))?;
    let padding = if name == "snapshot.window" { 0.0 } else { params.f64("padding").unwrap_or(0.0) };
    let crop = device_rect(area, padding, scale, image.width(), image.height()).ok_or_else(|| DevError::invalid_params("the area lies outside the window"))?;
    let whole = crop.x == 0 && crop.y == 0 && crop.width == image.width() && crop.height == image.height();
    let logical = bounds_json((f64::from(crop.x) / scale) as f32, (f64::from(crop.y) / scale) as f32, (f64::from(crop.width) / scale) as f32, (f64::from(crop.height) / scale) as f32);
    let meta = json!({ "target": target, "scaleFactor": scale, "bounds": logical });
    Ok(Capture { image, crop: (!whole).then_some(crop), meta })
}
