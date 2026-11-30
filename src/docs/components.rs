//! The components the site's pages may use, and what the app does with each. A test fails when
//! a page uses one that is in neither list, so the site and the app never drift apart.

/// Components the app draws itself.
pub const DRAWN: &[&str] = &[
    "Accordion", "Accordions", "Callout", "Card", "Cards", "Download", "DownloadBand", "DownloadTable", "FeatureCard", "FeatureCards", "File", "Files",
    "Folder", "Illustration", "Kbd", "LevelBadge", "NextStep", "NextSteps", "Screenshot", "ScreenshotGrid", "Shortcut", "Step", "Steps", "Tab", "Tabs", "UiLabel",
];

/// Components drawn as what they hold, with the reason.
pub const DEGRADES: &[(&str, &str)] = &[
    ("ImageZoom", "a capture already opens larger when clicked"),
    ("Reveal", "the page enters with the app's own motion"),
    ("InlineTOC", "the table of contents is part of every page"),
];

/// Whether the app knows component `name`.
pub fn is_known(name: &str) -> bool {
    DRAWN.contains(&name) || DEGRADES.iter().any(|(known, _)| *known == name)
}
