//! "Agent from a description" (the sheet, its prompt, chips, preview and actions); see the
//! parent module for the rules.

/// The sheet's body.
pub const CONJURE: &str = "conjure-sheet";
/// `conjure-mode:<one|panel>`.
pub const CONJURE_MODE: &str = "conjure-mode";
pub const CONJURE_PROMPT: &str = "conjure-prompt";
/// `conjure-example:<chip>`.
pub const CONJURE_EXAMPLE: &str = "conjure-example";
pub const CONJURE_GENERATE: &str = "conjure-generate";
pub const CONJURE_ROLL: &str = "conjure-roll";
/// The explainer's own "Roll at random".
pub const CONJURE_ROLL_FALLBACK: &str = "conjure-roll-fallback";
pub const CONJURE_PREVIEW: &str = "conjure-preview";
/// `conjure-tweak:<tweak>`.
pub const CONJURE_TWEAK: &str = "conjure-tweak";
/// `conjure-panel-card:<index>`.
pub const CONJURE_PANEL_CARD: &str = "conjure-panel-card";
pub const CONJURE_CREATE: &str = "conjure-create";
pub const CONJURE_OPEN_FORGE: &str = "conjure-open-forge";
pub const CONJURE_EXPLAINER: &str = "conjure-explainer";
pub const CONJURE_BORN: &str = "conjure-born";
/// "Describe an agent…" on the empty roster.
pub const ROSTER_EMPTY_DESCRIBE: &str = "roster-empty-describe";

/// Every id above (chained to the catalogue by the capture targets).
pub const CONJURE_IDS: &[&str] = &[
    CONJURE, CONJURE_MODE, CONJURE_PROMPT, CONJURE_EXAMPLE, CONJURE_GENERATE, CONJURE_ROLL, CONJURE_ROLL_FALLBACK, CONJURE_PREVIEW,
    CONJURE_TWEAK, CONJURE_PANEL_CARD, CONJURE_CREATE, CONJURE_OPEN_FORGE, CONJURE_EXPLAINER, CONJURE_BORN, ROSTER_EMPTY_DESCRIBE,
];
