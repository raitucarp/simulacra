//! Actions as steps: most verbs are developer API methods under a short name, so their
//! parameters are checked against the API's own catalogue.

use super::shot::Action;
use crate::devapi::catalogue::method;
use crate::devapi::params::Params;
use crate::devapi::schema::MethodSpec;
use serde_json::{Map, Value};

/// The verb that takes a picture.
pub const SNAPSHOT: &str = "snapshot";

/// Verbs that call one API method: `(verb, method, parameter renamed from, to)`.
const CALLS: &[(&str, &str, Option<(&str, &str)>)] = &[
    ("nav", "nav.go", None),
    ("settings", "settings.open", None),
    ("close_settings", "settings.close", None),
    ("set", "settings.set", None),
    ("command", "commands.run", None),
    ("reveal", "post.reveal", Some(("post", "id"))),
    ("composer", "composer.open", None),
    ("palette", "palette.open", None),
    ("network", "networks.select", None),
    ("theme", "appearance.set", None),
    ("resize", "windows.resize", None),
    ("click", "input.click", None),
    ("double_click", "input.double_click", None),
    ("right_click", "input.right_click", None),
    ("hover", "input.hover", None),
    ("scroll", "input.scroll", None),
    ("drag", "input.drag", None),
    ("open_menu", "menu.open", None),
    ("type", "input.type", None),
    ("key", "input.key", None),
    ("import", "files.import", None),
];

/// What a picture shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// The whole window.
    Window,
    /// One element (a query).
    Element(Map<String, Value>),
    /// A rectangle in logical pixels: x, y, width, height.
    Region([f64; 4]),
    /// Every open menu with its submenus.
    Menu,
    /// What changed since the last `mark`: a popover, dialog or toast that opened.
    Change,
}

/// A picture to take.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub id: String,
    pub frame: Frame,
    /// Logical pixels kept around an element or a change.
    pub padding: f64,
    /// Edges cut off afterwards, in logical pixels: left, top, right, bottom.
    pub crop: [f64; 4],
}

/// One step of a run.
#[derive(Debug, Clone)]
pub enum Step {
    Call(&'static MethodSpec, Params),
    /// Remembers how the window looks now.
    Mark,
    Pause(u64),
    Picture(Picture),
}

/// `action` as a step.
pub fn step(action: &Action) -> Result<Step, String> {
    match action.verb.as_str() {
        "mark" => only(&action.params, &[]).map(|()| Step::Mark),
        "wait" => wait(&action.params),
        SNAPSHOT => picture(&action.params).map(Step::Picture),
        verb => {
            let (_, name, renamed) = CALLS.iter().find(|(known, _, _)| *known == verb).ok_or_else(|| format!("no verb `{verb}`"))?;
            call(name, rename(&action.params, *renamed))
        }
    }
}

fn rename(params: &Map<String, Value>, renamed: Option<(&str, &str)>) -> Map<String, Value> {
    let rename = |key: &String| renamed.filter(|(from, _)| from == key).map_or_else(|| key.clone(), |(_, to)| to.to_string());
    params.iter().map(|(key, value)| (rename(key), value.clone())).collect()
}

fn call(name: &str, params: Map<String, Value>) -> Result<Step, String> {
    let spec = method(name).ok_or_else(|| format!("the API has no method {name}"))?;
    let params = Params::parse(spec, Value::Object(params)).map_err(|err| err.to_string())?;
    Ok(Step::Call(spec, params))
}

/// `wait {ms}` pauses, `wait {target…}` waits for an element, `wait` for the UI to settle.
fn wait(params: &Map<String, Value>) -> Result<Step, String> {
    if let Some(ms) = params.get("ms") {
        only(params, &["ms"])?;
        return ms.as_u64().map(Step::Pause).ok_or_else(|| "`ms` is a whole number".to_string());
    }
    let names_element = ["target", "id", "label", "role", "text"].iter().any(|key| params.contains_key(*key));
    call(if names_element { "wait.element" } else { "wait.idle" }, params.clone())
}

fn picture(params: &Map<String, Value>) -> Result<Picture, String> {
    let id = params.get("id").and_then(Value::as_str).filter(|id| !id.is_empty()).ok_or("a snapshot needs an `id`")?;
    let of = params.get("of").and_then(Value::as_str).unwrap_or("window");
    let query: Map<String, Value> = params.iter().filter(|(key, _)| matches!(key.as_str(), "target" | "label" | "role" | "text" | "index")).map(|(key, value)| (key.clone(), value.clone())).collect();
    let frame = match of {
        "window" => Frame::Window,
        "menu" => Frame::Menu,
        "change" => Frame::Change,
        "element" if query.is_empty() => return Err(format!("{id}: an element snapshot needs a target, label, role or text")),
        "element" => Frame::Element(query.clone()),
        "region" => Frame::Region(numbers(params, "region")?.ok_or_else(|| format!("{id}: give `region` as [x, y, width, height]"))?),
        other => return Err(format!("{id}: a snapshot is of window, element, region, menu or change, not `{other}`")),
    };
    let mut allowed = vec!["id", "of", "padding", "crop", "region"];
    if matches!(frame, Frame::Element(_)) {
        allowed.extend(["target", "label", "role", "text", "index"]);
    }
    only(params, &allowed)?;
    let padding = params.get("padding").and_then(Value::as_f64).unwrap_or(0.0);
    Ok(Picture { id: id.to_string(), frame, padding, crop: numbers(params, "crop")?.unwrap_or_default() })
}

/// Four numbers under `key`.
fn numbers(params: &Map<String, Value>, key: &str) -> Result<Option<[f64; 4]>, String> {
    let Some(value) = params.get(key) else { return Ok(None) };
    let list: Option<Vec<f64>> = value.as_array().map(|items| items.iter().filter_map(Value::as_f64).collect());
    list.and_then(|list| <[f64; 4]>::try_from(list).ok()).map(Some).ok_or_else(|| format!("`{key}` is four numbers"))
}

/// Refuses parameters other than `allowed`.
fn only(params: &Map<String, Value>, allowed: &[&str]) -> Result<(), String> {
    match params.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(key) => Err(format!("unknown parameter `{key}`")),
        None => Ok(()),
    }
}
