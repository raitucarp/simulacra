//! Group orders, default sentences and placeholder templates of the catalog.

/// Groups shown most, in the order a pack is generated.
pub const VISIBLE_ORDER: [&str; 14] = ["splash", "empty", "spot", "guide", "guides", "notice", "steps", "classes", "settings", "import", "palace", "garden", "journey", "vault"];
/// Groups after the trait cards.
pub const LATE_ORDER: [&str; 4] = ["symbols", "palettes", "palette_steps", "palette_categories"];
pub const LAYERED_ORDER: [&str; 2] = ["portrait", "forms"];
pub const BODY_ORDER: [&str; 2] = ["body_kind", "body_form"];
/// Groups always generated one image at a time.
pub const SINGLE_GROUPS: [&str; 2] = ["splash", "palace"];
pub const NO_TEXT: &str = "no text, letters, numbers, logos or UI chrome anywhere in the image";
pub const TRAIT_SENTENCE: &str = "an option card for one trait of a persona";
/// Groups whose label names a concrete thing (drawn as such, not as a metaphor).
pub const CONCRETE_GROUPS: [&str; 9] = ["palace", "import", "garden", "journey", "symbols", "palette_categories", "doc_kind", "settings", "vault"];
/// Separator between a code and a name in trait labels ("INTJ · Architect").
pub const LABEL_SEPARATOR: &str = " · ";
pub const LAYER_KEEP: &str = "keep the exact position, size and outline of the reference layer on its square 256x256 layer canvas, because it is stacked with other layers; draw only this layer";
pub const CANVAS_FILL: &str = "fill the whole canvas edge to edge like the reference, keeping its layout";

pub const PLACEHOLDER_PROMPT: &str = "Illustration for a desktop app, {pack} style. Subject: {subject}. Rules: {constraints}. Canvas {canvas} (aspect {aspect}); the subject centred with generous padding. Solid pure magenta #FF00FF background, flat and even, with no shadow or gradient on it; no magenta in the subject.";
pub const PLACEHOLDER_SHEET: &str = "A sprite sheet of {rows} rows by {cols} columns of separate illustrations for a desktop app, {pack} style, each centred in its own cell of the reference sheet and never crossing into a neighbour. Aspect {aspect}.\n{cells}\nNo text, letters, numbers or logos. Solid pure magenta #FF00FF background between and around the cells; no magenta in the subjects.";

/// Whether `group` has a place of its own in the order (any other group is a trait).
pub fn is_special(group: &str) -> bool {
    [&VISIBLE_ORDER[..], &LATE_ORDER, &LAYERED_ORDER, &BODY_ORDER].iter().any(|order| order.contains(&group))
}

/// The default sentence describing a group.
pub fn group_sentence(group: &str) -> Option<&'static str> {
    Some(match group {
        "splash" => "the app's brand mark, shown on the splash screen",
        "empty" => "an empty-state scene shown when a list or view has nothing in it yet",
        "spot" => "a small spot illustration used beside headers and tips",
        "guide" => "Mnemo the owl, the app's friendly guide, in one pose",
        "guides" => "a small scene of a visual guide that explains one screen or control without words",
        "notice" => "the art beside a notice or status message",
        "steps" => "a wide banner for one step of the agent creation wizard",
        "classes" => "full-height character art of an archetype class",
        "settings" => "the header art of one settings category",
        "import" => "the art of one kind of imported file",
        "palace" => "a memory-palace room scene with five landmarks along a walk from left to right",
        "garden" => "one growth stage of a digital-garden note, drawn as a round badge",
        "journey" => "one piece of the Journey (a badge medal, a trophy on its plinth, a class emblem, a quest scene, a tree at a growth stage in a season, a garden flower, a building's roof or a Pomodoro scene)",
        "vault" => "the wide banner of the knowledge vault's subject index",
        "symbols" => "a bullet-journal symbol shown in place of a post's avatar, drawn as a round badge",
        "palettes" => "full-height art of a ready-made persona",
        "palette_steps" => "an option card of a ready-made persona",
        "palette_categories" => "the icon card of a category of ready-made personas",
        "portrait" => "one layer of a layered human portrait avatar",
        "forms" => "one layer of a layered non-human avatar",
        "body_kind" => "an option card of one kind of non-human body",
        "body_form" => "an option card of one non-human body form",
        _ => return None,
    })
}

/// The key-colour rule of a layer's tint role.
pub fn layer_constraint(role: &str) -> Option<&'static str> {
    Some(match role {
        "skin" => "paint all skin in neutral mid-grey #808080 (shade it with lighter and darker greys only); it is recoloured at runtime",
        "hair" => "paint all hair in neutral mid-grey #808080 (shade it with lighter and darker greys only); it is recoloured at runtime",
        "primary+secondary" => "paint the main body colour in neutral mid-grey #808080 and the second colour in pure cyan #00FFFF (shading only as lighter and darker tones of those two); both are recoloured at runtime",
        "secondary" => "paint markings that use the second colour in pure cyan #00FFFF; they are recoloured at runtime",
        _ => return None,
    })
}

pub const ABOUT: &str = "Simulacra illustration catalog: every Classic illustration key and how to make it in each pack. Generated by `illustration-catalog` from assets/illustrations/, tools/illustrations/subjects.json, styles/<pack>.md and locales/en.yml. Do not edit by hand; edit those inputs and rebuild.";
pub const LATER_JOURNEY: &str = "The Journey art has its Classic templates under \"journey/\" (badges, trophies, class emblems, quest scenes, trees by season and growth stage, flowers, roofs, Pomodoro scenes). Placeholder, filled later: celebrations and a hero.";
pub const LATER_GUIDES: &str = "The visual guides (\"How this works\" cards, the onboarding tour and coach marks) have Classic scenes under \"guides/\" and are generated like any other group.";
