//! The Rules screen (if-then posts); see the parent module for the rules.

/// The screen, and `rules-tab:<tab>`.
pub const RULES: &str = "rules-root";
pub const RULES_TAB: &str = "rules-tab";
pub const RULES_NEW: &str = "rules-new";
pub const RULES_PAUSE: &str = "rules-pause";
/// `rule-card:<rule>`, `rule-recipe:<recipe>` and `rule-run:<run>`.
pub const RULE_CARD: &str = "rule-card";
pub const RULE_RECIPE: &str = "rule-recipe";
pub const RULE_RUN: &str = "rule-run";
pub const RULE_EDITOR: &str = "rule-editor";
pub const RULE_TRY: &str = "rule-try";
pub const RULE_SAVE: &str = "rule-save";
pub const RULE_CANCEL: &str = "rule-cancel";
/// The When chip; the editor's other chips are `rule-if-<n>-kind` and `rule-then-<n>-kind`.
pub const RULE_WHEN: &str = "rule-when-kind";
/// "Rules on this post" in the inspector.
pub const RULE_INSPECTOR: &str = "inspector-rules";
