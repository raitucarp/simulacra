//! The agent-backed operators: what each asks, by parameter.

use super::{AiOp, Family, ParamSpec};

const AMOUNT: ParamSpec = ParamSpec::choice("amount", &["a_little", "double"], "a_little");
const REGISTER: ParamSpec = ParamSpec::choice("register", &["formal", "casual"], "formal");
const TENSE: ParamSpec = ParamSpec::choice("tense", &["past", "present", "future"], "past");
const VOICE: ParamSpec = ParamSpec::choice("voice", &["active", "passive"], "active");
const STRENGTH: ParamSpec = ParamSpec::int("strength", 1, 3, 2);
const SOURCE: ParamSpec = ParamSpec::choice("source", &["journey", "war", "building", "plant", "machine", "light", "water", "container"], "journey");
const TARGET: ParamSpec = ParamSpec::choice("target", &["auto", "love", "argument", "time", "ideas", "life", "mind", "work"], "auto");
const TONE: ParamSpec = ParamSpec::choice("tone", &["warm", "cool", "wry", "earnest", "urgent", "calm"], "warm");
const LEVEL: ParamSpec = ParamSpec::choice("level", &["plain", "neutral", "elevated"], "plain");
const AGENT: ParamSpec = ParamSpec::agent("agent");
const TEXTURE: ParamSpec = ParamSpec::choice("texture", &["plain", "ornate", "terse"], "plain");
const FOCUS: ParamSpec = ParamSpec::choice("focus", &["zero", "internal", "external"], "internal");
const DISTANCE: ParamSpec = ParamSpec::choice("distance", &["close", "middle", "far"], "close");
const ZOOM: ParamSpec = ParamSpec::choice("zoom", &["summary", "scene"], "scene");

pub const EXPAND: AiOp = AiOp { key: "expand", family: Family::Shape, icon: "maximize-2", params: &[AMOUNT], task: |p| format!("Expand the text ({}): add detail, examples and texture, no new claims.", p.choice(&AMOUNT).replace('_', " ")) };
pub const REGISTER_SHIFT: AiOp = AiOp { key: "register", family: Family::Grammar, icon: "languages", params: &[REGISTER], task: |p| format!("Shift the register to {}.", p.choice(&REGISTER)) };
pub const TENSE_SHIFT: AiOp = AiOp { key: "tense", family: Family::Grammar, icon: "clock", params: &[TENSE], task: |p| format!("Put every verb in the {} tense.", p.choice(&TENSE)) };
pub const VOICE_SHIFT: AiOp = AiOp { key: "voice", family: Family::Grammar, icon: "arrow-left-right", params: &[VOICE], task: |p| format!("Rewrite the clauses in the {} voice.", p.choice(&VOICE)) };
pub const DEFAMILIARIZE: AiOp = AiOp {
    key: "defamiliarize",
    family: Family::Figure,
    icon: "wand-sparkles",
    params: &[STRENGTH],
    task: |p| format!("Defamiliarize it (Shklovsky): describe familiar things as if seen for the first time, without naming them; strength {} of 3.", p.int(&STRENGTH)),
};
pub const METAPHOR: AiOp = AiOp {
    key: "metaphor",
    family: Family::Figure,
    icon: "lightbulb",
    params: &[SOURCE, TARGET],
    task: |p| {
        let target = match p.choice(&TARGET) {
            "auto" => "the text's main subject".to_string(),
            target => target.to_string(),
        };
        format!("Carry one conceptual metaphor through it (Lakoff and Johnson): map the source domain {} onto the target domain {target}, consistently.", p.choice(&SOURCE).to_uppercase())
    },
};
pub const CHIASMUS: AiOp = AiOp { key: "chiasmus", family: Family::Figure, icon: "repeat", params: &[], task: |_| "Work one chiasmus into it: two phrases whose key terms return in reverse order (A B, B A).".to_string() };
pub const ANAPHORA: AiOp = AiOp { key: "anaphora", family: Family::Figure, icon: "rows-3", params: &[], task: |_| "Use anaphora: start successive sentences or clauses with the same words.".to_string() };
pub const TRICOLON: AiOp = AiOp { key: "tricolon", family: Family::Figure, icon: "list-ordered", params: &[], task: |_| "Shape its strongest point as a tricolon: three parallel parts, rising in length or force.".to_string() };
pub const TONE_SHIFT: AiOp = AiOp { key: "tone", family: Family::Material, icon: "heart", params: &[TONE], task: |p| format!("Give it a {} tone.", p.choice(&TONE)) };
pub const DICTION: AiOp = AiOp { key: "diction", family: Family::Material, icon: "book-open-text", params: &[LEVEL], task: |p| format!("Move the diction to a {} level of vocabulary.", p.choice(&LEVEL)) };
pub const PERSONA: AiOp = AiOp { key: "persona", family: Family::Material, icon: "venetian-mask", params: &[AGENT], task: |_| "Rewrite it in your own voice: your diction, rhythm and habits of phrase.".to_string() };
pub const TEXTURE_SHIFT: AiOp = AiOp { key: "texture", family: Family::Material, icon: "paintbrush", params: &[TEXTURE], task: |p| format!("Give the prose a {} texture.", p.choice(&TEXTURE)) };
pub const FOCALIZATION: AiOp = AiOp {
    key: "focalization",
    family: Family::Camera,
    icon: "target",
    params: &[FOCUS],
    task: |p| format!("Change the focalization (Genette) to {}: who sees and knows what is told.", p.choice(&FOCUS)),
};
pub const DISTANCE_SHIFT: AiOp = AiOp { key: "distance", family: Family::Camera, icon: "compass", params: &[DISTANCE], task: |p| format!("Set the narrative distance to {}.", p.choice(&DISTANCE)) };
pub const ZOOM_SHIFT: AiOp = AiOp {
    key: "zoom",
    family: Family::Camera,
    icon: "search",
    params: &[ZOOM],
    task: |p| match p.choice(&ZOOM) {
        "summary" => "Zoom out to summary: compress time, tell what happened over its span.".to_string(),
        _ => "Zoom in to scene: slow time to the moment, with concrete action and detail.".to_string(),
    },
};
