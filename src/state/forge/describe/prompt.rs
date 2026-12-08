//! The LLM instruction for turning a free-form description into a character sheet.

use super::{describable_hours, describable_scores, describable_sets, describable_toggles, describable_traits, DESCRIBABLE_COUNTS, DESCRIBABLE_TEXT};
use crate::state::forge::fields::{MAX_HOUR, MAX_SCORE};

const INTRO: &str = "You are filling in a character sheet for a thoughtful member of a small online discussion network. Members are usually human, but may be any kind of being (a creature, a plant, an everyday object, an element, a machine, a place or an abstraction); if the description names one, set body_kind and form to match. Read the description below and reply with ONLY one JSON object: no prose, no comments, no code fences. Include only the keys you can reasonably infer and leave the others out.";
const TEXT_HEADING: &str = "String keys (plain text; system_prompt is a standing instruction to them in the second person, prompt_template is only used with assembly_strategy custom_template):";
const COUNT_HEADING: &str = "Whole-number keys:";
const SCORE_HEADING_PREFIX: &str = "Score keys (integers from 0 to ";
const HOUR_HEADING_PREFIX: &str = "Hour keys (local hours, integers from 0 to ";
const HEADING_SUFFIX: &str = "):";
const TOGGLE_HEADING: &str = "Boolean keys (true or false):";
const CHOICE_HEADING: &str = "Choice keys (use exactly one of the listed values, spelled exactly):";
const SET_HEADING: &str = "List keys (a JSON array of any of the listed values, spelled exactly):";
const DESCRIPTION_HEADING: &str = "Description:";
const FENCE: &str = "\"\"\"";
const BULLET: &str = "- ";
const CHOICE_SEPARATOR: &str = " | ";
const KEY_SEPARATOR: &str = ": ";
const LIST_SEPARATOR: &str = ", ";

fn bullet_list<'a>(keys: impl Iterator<Item = &'a str>) -> String {
    format!("{BULLET}{}", keys.collect::<Vec<_>>().join(LIST_SEPARATOR))
}

fn option_line(path: &str, options: &[&str]) -> String {
    format!("{BULLET}{path}{KEY_SEPARATOR}{}", options.join(CHOICE_SEPARATOR))
}

/// Every allowed key with its value type and options.
fn key_sections() -> Vec<String> {
    let mut lines = vec![TEXT_HEADING.to_string(), bullet_list(DESCRIBABLE_TEXT.iter().map(|f| f.path()))];
    lines.push(COUNT_HEADING.to_string());
    lines.push(bullet_list(DESCRIBABLE_COUNTS.iter().map(|f| f.path())));
    lines.push(format!("{SCORE_HEADING_PREFIX}{MAX_SCORE}{HEADING_SUFFIX}"));
    lines.push(bullet_list(describable_scores().iter().map(|f| f.path())));
    lines.push(format!("{HOUR_HEADING_PREFIX}{MAX_HOUR}{HEADING_SUFFIX}"));
    lines.push(bullet_list(describable_hours().iter().map(|f| f.path())));
    lines.push(TOGGLE_HEADING.to_string());
    lines.push(bullet_list(describable_toggles().iter().map(|f| f.path())));
    lines.push(CHOICE_HEADING.to_string());
    lines.extend(describable_traits().into_iter().map(|field| option_line(field.path(), &field.option_keys())));
    lines.push(SET_HEADING.to_string());
    lines.extend(describable_sets().iter().map(|field| option_line(field.path(), &field.option_keys())));
    lines
}

/// The full prompt for `description`: allowed keys, value types and every enum option.
pub fn describe_prompt(description: &str) -> String {
    describe_prompt_with(description, &[])
}

/// [`describe_prompt`] with extra instructions (more keys, how complete to be) before the
/// description.
pub fn describe_prompt_with(description: &str, rules: &[String]) -> String {
    let mut lines = vec![INTRO.to_string(), String::new()];
    lines.extend(key_sections());
    if !rules.is_empty() {
        lines.push(String::new());
        lines.extend(rules.iter().cloned());
    }
    lines.extend([String::new(), DESCRIPTION_HEADING.to_string(), FENCE.to_string()]);
    lines.push(description.trim().to_string());
    lines.push(FENCE.to_string());
    lines.join("\n")
}
