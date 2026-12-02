//! `input.key` and `input.type`: keystrokes into the focused element. Each key runs in its own
//! update, so the events it raises (a field's change) reach their listeners before the next
//! frame is drawn, as they do for a real key. In one update, a field that mirrors its model
//! (the Forge's) would be drawn with the old value and put it back.

use super::window::{render_frame, with_window};
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use gpui_kit::{App, AsyncApp, InputEvent, KeyDownEvent, KeyUpEvent, Keystroke, Window};
use serde_json::{json, Value};

/// `input.key`: space-separated chords, pressed in turn.
pub async fn keys(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let chords = params.req_str("keys")?.to_string();
    for chord in chords.split_whitespace() {
        cx.update(|cx| with_window(params.window(), cx, |window, cx| press(chord, window, cx)))?;
    }
    cx.update(|cx| with_window(params.window(), cx, |window, cx| {
        render_frame(window, cx);
        Ok(())
    }))?;
    Ok(json!({ "action": "key", "target": Value::Null }))
}

/// `input.type`: one keystroke per character.
pub async fn type_text(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let text = params.req_str("text")?.to_string();
    for character in text.chars() {
        cx.update(|cx| with_window(params.window(), cx, |window, cx| type_char(character, window, cx)))?;
    }
    cx.update(|cx| with_window(params.window(), cx, |window, cx| {
        render_frame(window, cx);
        Ok(())
    }))?;
    Ok(json!({ "action": "type", "target": Value::Null }))
}

fn press(chord: &str, window: &mut Window, cx: &mut App) -> DevResult<()> {
    let key = Keystroke::parse_with_os(chord, cx.platform_info().os).map_err(|err| DevError::invalid_params(format!("`{chord}` is not a key chord: {err}")))?;
    render_frame(window, cx);
    if matches!(key.key.as_str(), "enter" | "tab") {
        window.dispatch_event(KeyDownEvent { keystroke: key.clone(), is_held: false, prefer_character_input: false }.to_platform_input(), cx);
    } else {
        window.dispatch_keystroke(key.clone(), cx);
    }
    window.dispatch_event(KeyUpEvent { keystroke: key }.to_platform_input(), cx);
    Ok(())
}

fn type_char(character: char, window: &mut Window, cx: &mut App) -> DevResult<()> {
    let os = cx.platform_info().os;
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
    render_frame(window, cx);
    window.dispatch_keystroke(key, cx);
    Ok(())
}
