//! `input.*` and `menu.open`: pointer, wheel and key events dispatched into the window, the way
//! gpui-kit's test helpers do (move, down, up, each followed by a frame), but answering a missing
//! or ambiguous target with an error instead of a panic. The real pointer and keyboard are never
//! touched.

use super::tree::nodes_now;
use super::window::{render_frame, with_window};
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use crate::devapi::uitree::{resolve_one, split_path, ElementQuery};
use gpui_kit::{point, px, App, InputEvent, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollDelta, ScrollEvent, Window};
use serde_json::{json, Value};

/// Pointer steps of a drag.
const DRAG_STEPS: u32 = 8;

pub fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    with_window(params.window(), cx, |window, cx| match name {
        "input.key" => keys(params.req_str("keys")?, window, cx),
        "input.type" => type_text(params.req_str("text")?, window, cx),
        _ => pointer(name, params, window, cx),
    })
}

fn pointer(name: &str, params: &Params, window: &mut Window, cx: &mut App) -> DevResult<Value> {
    let modifiers = modifiers_of(params)?;
    let (at, target) = locate(params, ElementQuery::from_params(params), window, cx)?;
    match name {
        "input.click" => click(window, cx, at, MouseButton::Left, 1, modifiers),
        "input.double_click" => click(window, cx, at, MouseButton::Left, 2, modifiers),
        "input.right_click" => click(window, cx, at, MouseButton::Right, 1, modifiers),
        "menu.open" => {
            let button = if params.bool("context").unwrap_or(false) { MouseButton::Right } else { MouseButton::Left };
            click(window, cx, at, button, 1, modifiers);
        }
        "input.hover" => move_to(window, cx, at, None, modifiers),
        "input.scroll" => scroll(params, window, cx, at, modifiers),
        "input.drag" => {
            let to = match params.str("to") {
                Some(selector) => locate(&Params::default(), ElementQuery { target: split_path(selector), ..Default::default() }, window, cx)?.0,
                None => point(px(params.f64("toX").ok_or_else(|| DevError::invalid_params("give `to` or `toX` and `toY`"))? as f32), px(params.f64("toY").unwrap_or(0.0) as f32)),
            };
            drag(window, cx, at, to, modifiers);
        }
        other => return Err(DevError::internal(format!("{other} is not an input"))),
    }
    let action = name.trim_start_matches("input.");
    Ok(json!({ "action": action, "x": f32::from(at.x), "y": f32::from(at.y), "target": target }))
}

/// Where to point: the target's centre (or `x`, `y` into it), or the window point `x`, `y`.
fn locate(params: &Params, query: ElementQuery, window: &mut Window, cx: &mut App) -> DevResult<(Point<Pixels>, Option<String>)> {
    let offset = params.f64("x").zip(params.f64("y"));
    if query.is_empty() {
        let (x, y) = offset.ok_or_else(|| DevError::invalid_params("give a target (`target`, `id`, `label`, `role`, `text`) or `x` and `y`"))?;
        return Ok((point(px(x as f32), px(y as f32)), None));
    }
    let nodes = nodes_now(window, cx);
    let node = resolve_one(&nodes, &query)?;
    let (x, y, width, height) = node.bounds;
    let (dx, dy) = offset.unwrap_or((width / 2.0, height / 2.0));
    Ok((point(px((x + dx) as f32), px((y + dy) as f32)), Some(node.path())))
}

fn modifiers_of(params: &Params) -> DevResult<Modifiers> {
    let mut modifiers = Modifiers::default();
    for name in params.strs("modifiers") {
        match name.as_str() {
            "ctrl" | "control" => modifiers.control = true,
            "alt" | "option" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            "cmd" | "platform" | "win" | "super" => modifiers.platform = true,
            "fn" | "function" => modifiers.function = true,
            other => return Err(DevError::invalid_params(format!("unknown modifier `{other}`"))),
        }
    }
    Ok(modifiers)
}

fn move_to(window: &mut Window, cx: &mut App, position: Point<Pixels>, pressed_button: Option<MouseButton>, modifiers: Modifiers) {
    window.dispatch_event(MouseMoveEvent { position, pressed_button, modifiers }.to_platform_input(), cx);
    render_frame(window, cx);
}

fn click(window: &mut Window, cx: &mut App, position: Point<Pixels>, button: MouseButton, count: usize, modifiers: Modifiers) {
    move_to(window, cx, position, None, modifiers);
    for click_count in 1..=count {
        window.dispatch_event(MouseDownEvent { button, position, modifiers, click_count, first_mouse: false }.to_platform_input(), cx);
        render_frame(window, cx);
        window.dispatch_event(MouseUpEvent { button, position, modifiers, click_count }.to_platform_input(), cx);
        render_frame(window, cx);
    }
}

fn scroll(params: &Params, window: &mut Window, cx: &mut App, position: Point<Pixels>, modifiers: Modifiers) {
    let (dx, dy) = (params.f64("deltaX").unwrap_or(0.0) as f32, params.f64("deltaY").unwrap_or(0.0) as f32);
    let delta = if params.bool("lines").unwrap_or(false) { ScrollDelta::Lines(point(dx, dy)) } else { ScrollDelta::Pixels(point(px(dx), px(dy))) };
    move_to(window, cx, position, None, modifiers);
    window.dispatch_event(ScrollEvent { position, delta, modifiers, ..Default::default() }.to_platform_input(), cx);
    render_frame(window, cx);
}

fn drag(window: &mut Window, cx: &mut App, from: Point<Pixels>, to: Point<Pixels>, modifiers: Modifiers) {
    move_to(window, cx, from, None, modifiers);
    window.dispatch_event(MouseDownEvent { button: MouseButton::Left, position: from, modifiers, click_count: 1, first_mouse: false }.to_platform_input(), cx);
    for step in 1..=DRAG_STEPS {
        let t = step as f32 / DRAG_STEPS as f32;
        move_to(window, cx, point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t), Some(MouseButton::Left), modifiers);
    }
    window.dispatch_event(MouseUpEvent { button: MouseButton::Left, position: to, modifiers, click_count: 1 }.to_platform_input(), cx);
    render_frame(window, cx);
}

/// `input.key`: space-separated chords, pressed in turn.
fn keys(chords: &str, window: &mut Window, cx: &mut App) -> DevResult<Value> {
    let os = cx.platform_info().os;
    for chord in chords.split_whitespace() {
        let key = Keystroke::parse_with_os(chord, os).map_err(|err| DevError::invalid_params(format!("`{chord}` is not a key chord: {err}")))?;
        render_frame(window, cx);
        if matches!(key.key.as_str(), "enter" | "tab") {
            window.dispatch_event(KeyDownEvent { keystroke: key.clone(), is_held: false, prefer_character_input: false }.to_platform_input(), cx);
        } else {
            window.dispatch_keystroke(key.clone(), cx);
        }
        window.dispatch_event(KeyUpEvent { keystroke: key }.to_platform_input(), cx);
        render_frame(window, cx);
    }
    Ok(json!({ "action": "key", "target": Value::Null }))
}

/// `input.type`: one keystroke per character into the focused element.
fn type_text(text: &str, window: &mut Window, cx: &mut App) -> DevResult<Value> {
    let os = cx.platform_info().os;
    render_frame(window, cx);
    for character in text.chars() {
        let typed = character.to_string();
        let named = match character {
            ' ' => "space",
            '\n' => "enter",
            '\t' => "tab",
            _ => typed.as_str(),
        };
        let parsed = Keystroke::parse_with_os(&typed, os).or_else(|_| Keystroke::parse_with_os(named, os));
        let mut key = parsed.map_err(|err| DevError::invalid_params(format!("cannot type {character:?}: {err}")))?;
        key.key_char = Some(typed);
        window.dispatch_keystroke(key, cx);
        render_frame(window, cx);
    }
    Ok(json!({ "action": "type", "target": Value::Null }))
}
