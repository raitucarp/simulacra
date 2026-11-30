//! The stand-in's sentences, and values shaped like a JSON schema.

use super::words::{hash, keywords};
use serde_json::{json, Map, Value};

const OPENERS: [&str; 6] = [
    "Consider the question from the other side:",
    "There is a quieter reading of this:",
    "I would put it differently.",
    "Grant the premise for a moment.",
    "The interesting part is not the claim but its edge:",
    "Here is the tension as I see it:",
];
const BODIES: [&str; 6] = [
    "what we call %w is less a thing than a practice, kept alive by how often we return to it.",
    "if %w holds, then the burden shifts to explaining why it so rarely feels that way from inside.",
    "the link between %w and %v is doing more work in the argument than either term alone.",
    "%w names a pattern we notice after the fact; the risk is mistaking the map for the walk.",
    "a good test is to ask what would change your mind about %w, and whether you would notice it.",
    "the strongest version of the opposing view treats %w as a consequence rather than a cause.",
];
const CLOSERS: [&str; 5] = [
    "What would count as evidence against it?",
    "I am not sure the distinction survives contact with practice.",
    "Worth revisiting after a week.",
    "That, at least, is where I would start.",
    "Which of these do you actually believe?",
];

/// What an answer is made from: two keywords and a number drawn from the whole request.
pub struct Context {
    pub w: String,
    pub v: String,
    pub seed: u32,
}

impl Context {
    /// The context of the last user message of `messages`.
    pub fn of(messages: &[Value]) -> Self {
        let last = messages.iter().rev().find(|message| message["role"] == "user").map(|message| &message["content"]);
        let text = match last {
            Some(Value::String(text)) => text.clone(),
            Some(other) => other.to_string(),
            None => String::new(),
        };
        let (w, v) = keywords(&text);
        Self { w, v, seed: hash(&text) }
    }

    fn shifted(&self, by: u32) -> Self {
        Self { w: self.w.clone(), v: self.v.clone(), seed: self.seed.wrapping_add(by) }
    }
}

/// Two or three sentences about the keywords.
pub fn prose(ctx: &Context, sentences: usize) -> String {
    let opener = OPENERS[ctx.seed as usize % OPENERS.len()];
    let body = BODIES[(ctx.seed >> 3) as usize % BODIES.len()].replace("%w", &ctx.w).replace("%v", &ctx.v);
    let body = if opener.ends_with('.') { capitalized(&body) } else { body };
    let mut parts = vec![opener.to_string(), body];
    if sentences > 2 {
        parts.push(CLOSERS[(ctx.seed >> 7) as usize % CLOSERS.len()].to_string());
    }
    parts.join(" ")
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// A value shaped like `schema`.
pub fn sample(schema: &Value, ctx: &Context, name: &str, depth: usize) -> Value {
    if depth > 6 || !schema.is_object() {
        return Value::Null;
    }
    if let Some(options) = schema["enum"].as_array().filter(|options| !options.is_empty()) {
        return options[ctx.seed as usize % options.len()].clone();
    }
    if let Some(constant) = schema.get("const") {
        return constant.clone();
    }
    if let Some(first) = ["anyOf", "oneOf"].iter().find_map(|key| schema[*key].get(0)) {
        return sample(first, ctx, name, depth + 1);
    }
    let kind = match &schema["type"] {
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).find(|kind| *kind != "null"),
        other => other.as_str(),
    };
    match kind {
        Some("object") => Value::Object(properties(schema, ctx, depth)),
        Some("array") => {
            let count = schema["minItems"].as_u64().unwrap_or(0).max(schema["maxItems"].as_u64().unwrap_or(3).min(3)) as u32;
            Value::Array((0..count).map(|i| sample(&schema["items"], &ctx.shifted(i * 7919), name, depth + 1)).collect())
        }
        Some("integer") => json!(schema["maximum"].as_i64().unwrap_or(4).min(schema["minimum"].as_i64().unwrap_or(1).max(1 + i64::from(ctx.seed % 4)))),
        Some("number") => {
            let (low, high) = (schema["minimum"].as_f64().unwrap_or(0.0), schema["maximum"].as_f64().unwrap_or(1.0));
            json!(((low + (f64::from(ctx.seed % 70) / 100.0 + 0.15) * (high - low)) * 100.0).round() / 100.0)
        }
        Some("boolean") => json!(ctx.seed.is_multiple_of(2)),
        _ => Value::String(text_for(name, ctx)),
    }
}

fn properties(schema: &Value, ctx: &Context, depth: usize) -> Map<String, Value> {
    let fields = schema["properties"].as_object().into_iter().flatten();
    fields.map(|(key, sub)| (key.clone(), sample(sub, ctx, key, depth + 1))).collect()
}

/// A string for the field called `name`.
fn text_for(name: &str, ctx: &Context) -> String {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if has(&["title", "name", "label", "term", "heading", "topic"]) {
        format!("{} and {}", capitalized(&ctx.w), ctx.v)
    } else if has(&["tag", "keyword"]) {
        ctx.w.clone()
    } else if name.contains("question") {
        format!("What would change your mind about {}?", ctx.w)
    } else {
        prose(ctx, 2)
    }
}
