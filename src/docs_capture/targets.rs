//! Whether what a shot names exists: dev ids, words of the interface or of the demo data,
//! tabs, Settings categories, commands, posts and fixtures.

use crate::devapi::fixtures;
use crate::devapi::host::NAV_TABS;
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::settings::SettingsTab;

/// Ids the kit gives its own controls, and ids the shell builds from data.
const KIT_IDS: &[&str] = &["popup-menu", "items", "submenu", "input", "input-state", "notification", "inspector-mode-menu"];
/// The words of the interface and of the demo data.
const ENGLISH: &str = include_str!("../../locales/en.yml");
const DATA: &[&str] = &[
    include_str!("../../assets/fixtures/demo_posts.json"),
    include_str!("../../assets/fixtures/demo_threads.json"),
    include_str!("../../assets/fixtures/demo_practice.json"),
    include_str!("../../assets/fixtures/demo_journal.json"),
    include_str!("../../assets/seed/posts.json"),
    include_str!("../../assets/seed/documents.json"),
    include_str!("../../assets/seed/networks.json"),
    include_str!("../../assets/seed/personas.json"),
];

/// Whether `segment` is a dev id, completes one (`post-item-demo_p36`, `nav:review`), or is the
/// kit's.
fn is_known(segment: &str) -> bool {
    let completes = |id: &str| segment.strip_prefix(id).is_some_and(|rest| id.ends_with('-') || rest.is_empty() || rest.starts_with([':', '-']));
    dev_ids::ALL.iter().chain(dev_ids::CONJURE_IDS).chain(dev_ids::CANVAS_IDS).chain(dev_ids::ALCHEMY_IDS).chain(dev_ids::FAILURE_IDS).chain(dev_ids::STORAGE_IDS).chain(dev_ids::UNDO_IDS).chain(dev_ids::NETWORK_IDS).chain(dev_ids::EMPTY_IDS).chain(dev_ids::IDENTITY_IDS).any(|id| completes(id)) || KIT_IDS.contains(&segment)
}

/// Whether every segment of `selector` is known.
pub fn is_known_selector(selector: &str) -> bool {
    !selector.is_empty() && selector.split('/').all(is_known)
}

/// Whether `words` are written somewhere in the interface or the demo data.
pub fn is_written(words: &str) -> bool {
    let words = words.to_lowercase();
    !words.trim().is_empty() && std::iter::once(&ENGLISH).chain(DATA).any(|text| text.to_lowercase().contains(&words))
}

/// Whether `id` is a post of the demo data or the seed.
pub fn is_post(id: &str) -> bool {
    let quoted = format!("\"{id}\"");
    DATA.iter().any(|text| text.contains(&format!("\"id\": {quoted}")))
}

pub fn is_tab(id: &str) -> bool {
    NAV_TABS.iter().any(|(tab, _)| *tab == id)
}

pub fn is_settings_tab(id: &str) -> bool {
    SettingsTab::ALL.iter().any(|tab| tab.id() == id)
}

pub fn is_command(key: &str) -> bool {
    CommandId::from_wire_key(key).is_some()
}

pub fn is_fixture(name: &str) -> bool {
    fixtures::NAMES.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names_are_found_and_others_are_not() {
        assert!(is_known_selector("post-overflow-btn-demo_p36") && is_known_selector("nav:review") && is_known_selector("title-bar"));
        assert!(!is_known_selector("") && !is_known_selector("no-such-thing") && !is_known_selector("title-bar/no-such-thing"));
        assert!(is_post("demo_p36") && is_post("post_3") && !is_post("demo_p99"));
        assert!(is_written("Keyboard shortcuts") && !is_written("xyzzy plugh"));
        assert!(is_tab("journey") && is_settings_tab("appearance") && is_fixture("demo") && !is_command("no_such_command"));
    }
}
