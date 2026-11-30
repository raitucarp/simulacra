//! The pure parts of the docs screen.

use super::columns::column_shares;
use super::history::History;
use super::layout::DocsLayout;
use super::learn_more::{learn_item, topic_of_place, topic_of_row, topic_of_tab};
use super::links::{links_of, step_link};
use super::reveal::reveal;
use super::rows::{row_of_anchor, rows_of, Choices, Frame, RowKind};
use super::table_rows::table_rows;
use super::tree_rows::{folders_around, tree_move, tree_rows, TreeKey, TreeKind, TreeMove};
use crate::docs::{library, Block, LearnTopic, Page};
use crate::theme::ThemeTokens;
use crate::ui::features::command_palette::{CommandId, COMMANDS, CommandKind};
use crate::ui::features::settings::catalog::all_rows;
use crate::ui::features::settings::SettingsTab;
use crate::ui::responsive::LayoutClass;
use gpui_kit::{px, ListOffset};
use std::collections::HashSet;

const PAGE: &str = "---\ntitle: T\n---\nIntro [a](/docs/a).\n\n## One\n\n| H | I |\n|---|---|\n| [b](/docs/b) | x |\n| y | z |\n\n<Steps>\n<Step>\n### First\nText.\n</Step>\n<Step>\nMore [c](/docs/c).\n</Step>\n</Steps>\n\n<Tabs items={['X', 'Y']}>\n<Tab>\nx\n</Tab>\n<Tab>\n### In Y\ny [d](/docs/d)\n</Tab>\n</Tabs>\n\n<Accordion title=\"Why\">\nBecause.\n</Accordion>\n";

fn page() -> Page {
    Page::parse("p", PAGE, false)
}

fn kinds(choices: &Choices) -> Vec<&'static str> {
    rows_of(&page(), choices)
        .iter()
        .map(|row| match &row.kind {
            RowKind::Header => "header",
            RowKind::Contents => "contents",
            RowKind::Heading { .. } => "heading",
            RowKind::TableRow(_) => "table",
            RowKind::Tabs { .. } => "tabs",
            RowKind::Accordion { .. } => "accordion",
            RowKind::Footer => "footer",
            RowKind::Block(_) => "block",
        })
        .collect()
}

#[test]
fn blocks_inside_steps_tables_and_tabs_are_rows_of_their_own() {
    let closed = ["header", "contents", "block", "heading", "table", "table", "table", "heading", "block", "block", "tabs", "block", "accordion", "footer"];
    assert_eq!(kinds(&Choices::default()), closed);
    let rows = rows_of(&page(), &Choices::default());
    assert_eq!(rows[7].frames, vec![Frame::Step { number: 1, first: true, last: false }]);
    assert_eq!(rows[8].frames, vec![Frame::Step { number: 1, first: false, last: false }]);
    assert_eq!(rows[9].frames, vec![Frame::Step { number: 2, first: true, last: true }]);
    assert_eq!(rows[11].frames, vec![Frame::Panel]);
    assert_eq!(row_of_anchor(&rows, "first"), Some(7));
    let RowKind::TableRow(last) = &rows[6].kind else { panic!("a table row") };
    assert!(last.last && !last.head);
}

#[test]
fn picks_change_only_the_rows_they_concern() {
    let before = rows_of(&page(), &Choices::default());
    let RowKind::Tabs { id, .. } = &before[10].kind else { panic!("tabs") };
    let mut choices = Choices::default();
    choices.tabs.insert(id.clone(), 1);
    let after = rows_of(&page(), &choices);
    assert_eq!(before[..10], after[..10]);
    assert_eq!(row_of_anchor(&after, "in-y"), Some(11));
    let RowKind::Accordion { id, .. } = &before[12].kind else { panic!("accordion") };
    choices.open.insert(id.clone());
    assert!(kinds(&choices).ends_with(&["accordion", "block", "footer"]));
    choices.tabs.insert("no such group".into(), 9);
    assert!(rows_of(&page(), &choices).len() > before.len());
}

#[test]
fn a_heading_in_a_hidden_panel_is_revealed() {
    let mut choices = Choices::default();
    assert!(reveal(&page().blocks, "in-y", &mut choices));
    assert!(row_of_anchor(&rows_of(&page(), &choices), "in-y").is_some());
    assert!(!reveal(&page().blocks, "nowhere", &mut choices));
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        for entry in &page.toc {
            let mut choices = Choices::default();
            reveal(&page.blocks, &entry.anchor, &mut choices);
            assert!(row_of_anchor(&rows_of(&page, &choices), &entry.anchor).is_some(), "{}#{}", meta.slug, entry.anchor);
        }
    }
}

#[test]
fn a_header_without_words_is_left_out() {
    let page = Page::parse("p", "| | |\n|---|---|\n| a | b |\n| c | d |\n", false);
    let Block::Table(table) = &page.blocks[0] else { panic!("a table") };
    let rows = table_rows(table);
    assert_eq!(rows.iter().map(|row| (row.head, row.first, row.last)).collect::<Vec<_>>(), vec![(false, true, false), (false, false, true)]);
}

#[test]
fn links_are_walked_in_reading_order() {
    let mut choices = Choices::default();
    choices.tabs.insert("/4".into(), 1);
    let links: Vec<usize> = rows_of(&page(), &choices).iter().flat_map(|row| links_of(&row.kind)).collect();
    assert_eq!(links.iter().map(|at| page().links[*at].clone()).collect::<Vec<_>>(), ["/docs/a", "/docs/b", "/docs/c", "/docs/d"]);
    assert_eq!(step_link(&links, None, true), Some(0));
    assert_eq!(step_link(&links, Some(0), true), Some(1));
    assert_eq!(step_link(&links, Some(3), true), None, "past the end the Tab key goes on");
    assert_eq!((step_link(&links, None, false), step_link(&links, Some(0), false), step_link(&[], None, false)), (Some(3), None, None));
}

#[test]
fn every_page_makes_rows() {
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        let rows = rows_of(&page, &Choices::default());
        assert!(rows.len() > 3, "{}", meta.slug);
    }
}

#[test]
fn column_shares_add_up_and_keep_short_columns_readable() {
    let page = Page::parse("p", &format!("| K | Text |\n|---|---|\n| a | {} |\n", "word ".repeat(80)), false);
    let Block::Table(table) = &page.blocks[0] else { panic!("a table") };
    let shares = column_shares(table);
    assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-4);
    assert!(shares[0] > 0.1 && shares[0] < shares[1], "{shares:?}");
}

#[test]
fn history_goes_back_and_forward_and_keeps_places() {
    let mut history = History::default();
    for slug in ["", "a", "a", "b"] {
        history.visit(slug);
    }
    assert_eq!((history.back().as_deref(), history.back().as_deref(), history.back()), (Some("a"), Some(""), None));
    assert_eq!(history.forward().as_deref(), Some("a"));
    history.visit("c");
    assert!(!history.can_go_forward() && history.can_go_back());
    assert_eq!(history.back().as_deref(), Some("a"));
    let place = ListOffset { item_ix: 4, offset_in_item: px(12.0) };
    history.remember("c", place);
    assert_eq!((history.place("c"), history.place("a")), (Some(place), None));
}

#[test]
fn every_key_binding_of_the_screen_parses() {
    assert_eq!(super::panel::bindings().len(), 13);
    assert_eq!(super::panel::mac_bindings().len(), 3);
}

#[test]
fn the_tree_folds_and_the_arrow_keys_walk_it() {
    let closed = tree_rows(library().tree(), &HashSet::new());
    assert!(closed.iter().all(|row| row.depth == 0));
    let open: HashSet<String> = folders_around("guides/shell/keyboard").into_iter().collect();
    assert_eq!(open, HashSet::from(["guides".into(), "guides/shell".into(), "guides/shell/keyboard".into()]));
    let rows = tree_rows(library().tree(), &open);
    assert!(rows.iter().any(|row| row.is_page("guides/shell/keyboard") && row.depth == 2));
    assert_eq!(tree_move(&rows, "guides/shell/keyboard", TreeKey::Left), TreeMove::To("guides/shell".into()));
    assert_eq!(tree_move(&rows, "guides/shell", TreeKey::Left), TreeMove::Toggle("guides/shell".into()));
    assert_eq!(tree_move(&rows, "concepts", TreeKey::Right), TreeMove::Toggle("concepts".into()));
    assert_eq!(tree_move(&rows, "guides/shell", TreeKey::Right), TreeMove::To("guides/shell/command-palette".into()));
    assert_eq!(tree_move(&rows, "", TreeKey::Up), TreeMove::Stay);
    assert_eq!(tree_move(&rows, "gone", TreeKey::Down), TreeMove::To("".into()), "a folded row is left for the first one");
    assert_eq!(tree_move(&rows, "", TreeKey::Last), TreeMove::To(rows.iter().rev().find_map(|row| row.key()).unwrap_or_default().into()));
    assert!(rows.iter().filter(|row| row.kind == TreeKind::Separator).all(|row| row.key().is_none()));
}

#[test]
fn panes_show_where_they_leave_the_text_room() {
    let theme = ThemeTokens::default();
    let layout = |class, width: f32| DocsLayout::of(class, Some(px(width)), &theme);
    assert_eq!(layout(LayoutClass::Wide, 1200.0), DocsLayout { tree: true, rail: true, compact: false });
    assert_eq!(layout(LayoutClass::Wide, 900.0), DocsLayout { tree: true, rail: false, compact: false });
    assert_eq!(layout(LayoutClass::Medium, 1000.0), DocsLayout { tree: true, rail: false, compact: false });
    assert_eq!(layout(LayoutClass::Medium, 660.0), DocsLayout { tree: false, rail: false, compact: false });
    assert_eq!(layout(LayoutClass::Compact, 1200.0), DocsLayout { tree: false, rail: false, compact: true });
    assert!(DocsLayout::of(LayoutClass::Wide, None, &theme).tree);
}

#[test]
fn learn_more_covers_every_place_and_settings_category() {
    for spec in COMMANDS.iter().filter(|spec| spec.kind == CommandKind::Screen) {
        assert!(topic_of_place(spec.id).is_some(), "{:?} has no docs page", spec.id);
    }
    assert_eq!(topic_of_place(CommandId::NewThread), None);
    assert!(SettingsTab::ALL.into_iter().all(|tab| library().page(topic_of_tab(tab).slug()).is_some()));
    let rows: Vec<LearnTopic> = all_rows().into_iter().filter_map(|(_, row)| topic_of_row(row)).collect();
    assert!(rows.len() >= 10, "{rows:?}");
    let item = learn_item(LearnTopic::Vault);
    assert!(item.action.is_some() && item.on_click.is_some());
}
