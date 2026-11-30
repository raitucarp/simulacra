//! The icons pages and folders name (`BookOpen`), as the app's own.

use crate::ui::icons::LucideIcon;

/// Icons the site's library calls something else.
const RENAMED: [(&str, LucideIcon); 3] = [("CircleHelp", LucideIcon::HelpCircle), ("ArchiveArrowUp", LucideIcon::ArchiveRestore), ("BookBookmark", LucideIcon::BookMarked)];
const PREFIX: &str = "icons/";
const SUFFIX: &str = ".svg";

/// `BookOpen` as `book-open` (a digit starts a new word too, as in `link-2`).
fn kebab(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (at, c) in name.chars().enumerate() {
        if at > 0 && (c.is_uppercase() || c.is_ascii_digit()) {
            out.push('-');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// The app's icon called `name`, if it has it.
pub fn docs_icon(name: &str) -> Option<LucideIcon> {
    if let Some((_, icon)) = RENAMED.iter().find(|(renamed, _)| *renamed == name) {
        return Some(*icon);
    }
    let path = format!("{PREFIX}{}{SUFFIX}", kebab(name));
    LucideIcon::ALL.iter().copied().find(|icon| icon.path() == path.as_str())
}

#[cfg(test)]
mod tests {
    use super::{docs_icon, kebab};
    use crate::docs::library;
    use crate::docs::NavNode;

    fn folder_icons(nodes: &[NavNode], out: &mut Vec<String>) {
        for node in nodes {
            if let NavNode::Folder(folder) = node {
                out.extend(folder.icon.clone());
                folder_icons(&folder.children, out);
            }
        }
    }

    #[test]
    fn names_become_file_names() {
        assert_eq!([kebab("BookOpen"), kebab("Link2"), kebab("X")], ["book-open", "link-2", "x"]);
        assert_eq!(docs_icon("NoSuchIcon"), None);
    }

    #[test]
    fn every_icon_the_docs_name_is_registered() {
        let mut names: Vec<String> = library().pages().filter_map(|meta| meta.icon.clone()).collect();
        folder_icons(library().tree(), &mut names);
        names.sort();
        names.dedup();
        let missing: Vec<&String> = names.iter().filter(|name| docs_icon(name).is_none()).collect();
        assert!(missing.is_empty(), "register these in src/ui/icons/catalog.rs: {missing:?}");
    }
}
