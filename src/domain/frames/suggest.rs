//! Agents on map-shaped boards: they are shown the pieces already there and asked for one new
//! element with a one-line reason, and optionally a link to one of those pieces with its own
//! reason, on a line of its own (`LINK: to 2, +, because …`). The link line is taken out of
//! the reply and kept on the piece's slot as a suggestion the user keeps or drops.

use super::links::{link_style, LinkStyle, PieceLink, Sign};
use super::place::Place;
use super::prompts::{fill_in_line_with, tool_prompt, PIECE_WORDS};
use super::regions::region_at;
use super::tool::ToolKey;
use super::tree::FillContext;
use crate::domain::canvas::LinkKind;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

/// A link an agent suggested from (or to) the piece it wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkSuggestion {
    /// The piece already on the board.
    pub other: PostId,
    /// The arrow points from the new piece to `other` (else from `other` to it).
    #[serde(default)]
    pub outward: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign: Option<Sign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<LinkKind>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

impl LinkSuggestion {
    /// The link it suggests, with `piece` the piece it was written with (id 0 until drawn).
    pub fn link(&self, piece: &PostId) -> PieceLink {
        let (from, to) = if self.outward { (piece, &self.other) } else { (&self.other, piece) };
        PieceLink { id: 0, from: from.clone(), to: to.clone(), sign: self.sign, kind: self.kind, label: self.label.clone(), why: self.why.clone() }
    }
}

/// How the link line is asked for, by link style.
fn link_how(style: LinkStyle) -> &'static str {
    match style {
        LinkStyle::Signed => "\"LINK: to 2, +, because <one line>\" (to: your element changes that one; from: that one changes yours; + when both move the same way, - when they move opposite ways)",
        LinkStyle::Labelled => "\"LINK: to 2, is part of, because <one line>\" (to: from your element to that one; from: the other way; the middle words name how they relate, such as leads to, is part of, causes, is an example of, supports, contradicts)",
    }
}

/// What an agent is told to fill `place` of a `tool` frame asking `question`, with `known`
/// the first lines of the pieces already on a map-shaped board (numbered from 1); any other
/// board is told the pieces around the place (`context`).
pub fn agent_line(tool: ToolKey, question: &str, place: &Place, known: &[String], context: &FillContext) -> Option<String> {
    let Some(style) = link_style(tool) else { return fill_in_line_with(tool, question, place, context) };
    let prompt = tool_prompt(tool)?;
    let ask = prompt.ask(region_at(tool, place)?.key)?;
    let mut line = format!(
        "You are helping think through \"{question}\" with the {name}. {brief} Add exactly one new element: {ask}. Reply with the element alone on the first line, in at most {PIECE_WORDS} words, then a second line starting \"Why: \" with one line on why it belongs. No preamble, no list and no hashtags.",
        question = question.trim(),
        name = prompt.name,
        brief = prompt.brief,
    );
    if !known.is_empty() {
        let listed: Vec<String> = known.iter().enumerate().map(|(i, text)| format!("{}. {}", i + 1, text.trim())).collect();
        line.push_str(&format!(" The board already holds: {}. If your element is linked to one of them, add a third line {}.", listed.join("; "), link_how(style)));
    }
    Some(line)
}

fn sign_of(words: &str) -> Option<Sign> {
    match words {
        "+" | "plus" | "same" => Some(Sign::Plus),
        "-" | "−" | "minus" | "opposite" => Some(Sign::Minus),
        _ => None,
    }
}

/// The relation `words` name: a canvas connection type, else the words themselves.
fn relation_of(words: &str) -> (LinkKind, String) {
    let lower = words.to_lowercase();
    let bare = ["is an ", "is a ", "is ", "are "].iter().find_map(|lead| lower.strip_prefix(lead)).unwrap_or(&lower);
    let kind = LinkKind::ALL.iter().copied().filter(|kind| *kind != LinkKind::Custom).find(|kind| kind.key().replace('_', " ") == bare);
    match (kind, bare) {
        (Some(kind), _) => (kind, String::new()),
        (None, "cause") => (LinkKind::Causes, String::new()),
        (None, "support") => (LinkKind::Supports, String::new()),
        _ => (LinkKind::Custom, words.to_string()),
    }
}

/// The suggestion a link line's text (after `LINK:`) makes, with `known` the pieces numbered.
fn parse_link(rest: &str, style: LinkStyle, known: &[PostId]) -> Option<LinkSuggestion> {
    let mut parts = rest.splitn(3, ',').map(str::trim);
    let mut target = parts.next()?.split_whitespace();
    let outward = match target.next()?.to_lowercase().as_str() {
        "to" => true,
        "from" => false,
        _ => return None,
    };
    let other = known.get(target.next()?.trim_matches(|c: char| !c.is_ascii_digit()).parse::<usize>().ok()?.checked_sub(1)?)?.clone();
    let middle = parts.next().unwrap_or_default().trim_matches(|c| c == '(' || c == ')' || c == '"');
    let why = parts.next().map(|why| why.strip_prefix("because").unwrap_or(why).trim().to_string()).unwrap_or_default();
    let mut suggestion = LinkSuggestion { other, outward, sign: None, kind: None, label: String::new(), why };
    match style {
        LinkStyle::Signed => suggestion.sign = sign_of(&middle.to_lowercase()),
        LinkStyle::Labelled => {
            let (kind, label) = relation_of(middle);
            (suggestion.kind, suggestion.label) = (Some(kind), label);
        }
    }
    Some(suggestion)
}

/// `reply` without its link line, and the link it suggests (`None` for a tool without links,
/// no link line, or one that names no piece of `known`).
pub fn split_reply(tool: ToolKey, reply: &str, known: &[PostId]) -> (String, Option<LinkSuggestion>) {
    let Some(style) = link_style(tool) else { return (reply.to_string(), None) };
    let is_link = |line: &str| line.trim_start().get(..5).is_some_and(|head| head.eq_ignore_ascii_case("link:"));
    let suggestion = reply.lines().find(|line| is_link(line)).and_then(|line| parse_link(&line.trim_start()[5..], style, known));
    let text: Vec<&str> = reply.lines().filter(|line| !is_link(line)).collect();
    (text.join("\n").trim().to_string(), suggestion)
}
