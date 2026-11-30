//! What is wrong with a set of shots, without running them: unreadable actions, names that do
//! not exist, pictures without an id of their own, changes without a mark.

use super::shot::Shot;
use super::step::{step, Frame, Step};
use super::targets::{is_command, is_fixture, is_known_selector, is_post, is_settings_tab, is_tab, is_written};
use crate::devapi::params::Params;
use serde_json::{Map, Value};
use std::collections::HashSet;

/// Everything wrong with `shots`, one line each.
pub fn problems(shots: &[Shot]) -> Vec<String> {
    let (mut found, mut ids, mut pictures) = (Vec::new(), HashSet::new(), HashSet::new());
    for shot in shots {
        let mut report = |problem: String| found.push(format!("{}: {problem}", shot.id));
        if !ids.insert(shot.id.as_str()) {
            report("another shot has this id".into());
        }
        if shot.subject.trim().is_empty() {
            report("what must it show? (`subject`)".into());
        }
        if !is_fixture(shot.fixture()) {
            report(format!("no fixture `{}`", shot.fixture()));
        }
        if shot.pictures().is_empty() {
            report("it takes no picture".into());
        }
        shot.pictures().into_iter().filter(|id| !id.is_empty() && !pictures.insert(id.to_string())).for_each(|id| report(format!("the picture `{id}` is taken twice")));
        steps(shot).into_iter().for_each(&mut report);
    }
    found
}

/// What is wrong with the actions of `shot`.
fn steps(shot: &Shot) -> Vec<String> {
    let (mut found, mut marked) = (Vec::new(), false);
    for (index, action) in shot.actions.iter().enumerate() {
        let place = format!("action {} ({})", index + 1, action.verb);
        let problem = match step(action) {
            Err(err) => Some(err),
            Ok(Step::Mark) => {
                marked = true;
                None
            }
            Ok(Step::Pause(_)) => None,
            Ok(Step::Call(spec, params)) => names(spec.name, &params),
            Ok(Step::Picture(picture)) => match picture.frame {
                Frame::Change if !marked => Some("a change needs an earlier `mark`".into()),
                Frame::Element(query) => query_problem(&query),
                _ => None,
            },
        };
        found.extend(problem.map(|problem| format!("{place}: {problem}")));
    }
    found
}

/// A name in a call that does not exist.
fn names(method: &str, params: &Params) -> Option<String> {
    let unknown = |key: &str, known: fn(&str) -> bool, what: &str| params.str(key).filter(|name| !known(name)).map(|name| format!("no {what} `{name}`"));
    match method {
        "nav.go" => unknown("tab", is_tab, "tab"),
        "settings.open" => unknown("tab", is_settings_tab, "Settings category"),
        "commands.run" => unknown("key", is_command, "command"),
        "post.reveal" => unknown("id", is_post, "post"),
        "composer.open" => unknown("post", is_post, "post"),
        "input.type" | "input.key" => None, // any text, any chord
        "files.import" => Some(super::files::missing(&params.0)).filter(|gone| !gone.is_empty()).map(|gone| format!("no sample file {} in docs/capture/files", gone.join(", "))),
        _ if method.starts_with("input.") || method == "menu.open" || method == "wait.element" => query_problem(&params.0),
        _ => None,
    }
}

/// An element query that names nothing known (a point in the window needs no query).
fn query_problem(query: &Map<String, Value>) -> Option<String> {
    let text = |key: &str| query.get(key).and_then(Value::as_str);
    let selector = ["target", "id", "to"].into_iter().filter_map(text).find(|selector| !is_known_selector(selector));
    let words = ["label", "text"].into_iter().filter_map(text).find(|words| !is_written(words));
    selector.map(|selector| format!("`{selector}` is not a known id")).or_else(|| words.map(|words| format!("`{words}` is written nowhere")))
}
