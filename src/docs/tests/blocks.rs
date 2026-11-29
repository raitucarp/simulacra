//! Block structure: headings, paragraphs, lists, tables, quotes, code.

use super::{blocks, paragraphs};
use crate::docs::model::Block;

fn list(block: &Block) -> (Option<usize>, Vec<(Option<bool>, Vec<String>)>) {
    let Block::List { ordered, items } = block else { panic!("not a list: {block:?}") };
    (*ordered, items.iter().map(|item| (item.task, paragraphs(&item.blocks))).collect())
}

#[test]
fn headings_have_levels_and_unique_anchors() {
    let found = blocks("# One\n## Two & three\n### Two & three ###\n####### seven");
    let headings: Vec<(u8, &str)> = found.iter().filter_map(|b| if let Block::Heading { level, anchor, .. } = b { Some((*level, anchor.as_str())) } else { None }).collect();
    assert_eq!(headings, vec![(1, "one"), (2, "two--three"), (3, "two--three-1")]);
    assert_eq!(paragraphs(&found), vec!["####### seven"], "seven marks are text");
}

#[test]
fn paragraphs_join_their_lines_and_end_at_blocks() {
    let found = blocks("one\ntwo  \nthree\n\nfour\n- item\n\n> quoted\nafter");
    assert_eq!(paragraphs(&found), vec!["one two\nthree", "four", "after"]);
    assert!(matches!(found[2], Block::List { .. }));
    assert!(matches!(&found[3], Block::Quote(inner) if paragraphs(inner) == ["quoted"]));
}

#[test]
fn lists_nest_continue_and_number() {
    let found = blocks("3. first\n   more of it\n\n   second paragraph\n4. **second**\n   - inner\n   - inner two\n     - deep\n\nafter");
    let (ordered, items) = list(&found[0]);
    assert_eq!(ordered, Some(3));
    assert_eq!(items[0].1, vec!["first more of it", "second paragraph"]);
    let Block::List { items, .. } = &found[0] else { unreachable!() };
    let (None, inner) = list(&items[1].blocks[1]) else { panic!("a nested bullet list") };
    assert_eq!(inner.len(), 2);
    assert_eq!(inner[1].1, vec!["inner two"]);
    assert_eq!(paragraphs(&found), vec!["after"]);
}

#[test]
fn task_items_lazy_lines_and_loose_lists() {
    let found = blocks("- [ ] open\n- [x] done\n\n- plain\nlazy line\n\ntext");
    let (_, items) = list(&found[0]);
    assert_eq!(items.iter().map(|(task, _)| *task).collect::<Vec<_>>(), vec![Some(false), Some(true), None]);
    assert_eq!(items[2].1, vec!["plain lazy line"]);
    assert_eq!(paragraphs(&found), vec!["text"]);
}

#[test]
fn a_bullet_is_not_an_emphasis_and_a_rule_is_not_a_bullet() {
    let found = blocks("**bold** start\n\n---\n\n* item");
    assert_eq!(paragraphs(&found), vec!["bold start"]);
    assert_eq!(found[1], Block::Rule);
    assert!(matches!(found[2], Block::List { .. }));
}

#[test]
fn fences_keep_their_text_and_longer_fences_hold_shorter_ones() {
    let found = blocks("````text\n```python\nprint(\"<Step>\")\n```\n````\n\n```bash\na\n\n  b\n```");
    assert_eq!(found[0], Block::Code { lang: Some("text".into()), code: "```python\nprint(\"<Step>\")\n```".into() });
    assert_eq!(found[1], Block::Code { lang: Some("bash".into()), code: "a\n\n  b".into() });
}

#[test]
fn a_fence_inside_a_list_item_belongs_to_it() {
    let found = blocks("1. do this:\n\n   ```sh\n   run\n   ```\n\n2. then that");
    let Block::List { items, .. } = &found[0] else { panic!("a list") };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].blocks[1], Block::Code { lang: Some("sh".into()), code: "run".into() });
}

#[test]
fn tables_split_at_unescaped_pipes_and_fill_short_rows() {
    let found = blocks("| A | B |\n|---|:-:|\n| `a \\| b` | two |\n| one |\n\nafter");
    let Block::Table(table) = &found[0] else { panic!("a table") };
    assert_eq!(table.header.iter().map(|c| c.plain()).collect::<Vec<_>>(), vec!["A", "B"]);
    let rows: Vec<Vec<String>> = table.rows.iter().map(|row| row.iter().map(|c| c.plain()).collect()).collect();
    assert_eq!(rows, vec![vec!["a | b".to_string(), "two".into()], vec!["one".into(), String::new()]]);
    assert_eq!(paragraphs(&found), vec!["after"]);
}

#[test]
fn a_table_with_an_empty_header_keeps_its_columns() {
    let Block::Table(table) = &blocks("| How | |\n|---|---|\n| one | two |")[0] else { panic!("a table") };
    assert_eq!((table.header.len(), table.rows[0].len()), (2, 2));
    assert_eq!(table.rows[0][1].plain(), "two");
}

#[test]
fn images_and_comments() {
    let found = blocks("![A map](/img/map.png \"title\")\n\n{/* not shown */}\n\ntext {/* nor this */}end");
    assert_eq!(found[0], Block::Image { src: "/img/map.png".into(), alt: "A map".into() });
    assert_eq!(paragraphs(&found), vec!["text end"]);
}

#[test]
fn broken_markup_stays_text() {
    for source in ["<Card title=", "</Step>\ntext", "<Steps>\n<Step>\nnever closed", "| a |\n", "```\nnever closed", "[a](b", "**a", "`a", "&nope;", "{open", "- ", "1.", "<", "\\"] {
        let _ = blocks(source);
    }
    assert_eq!(paragraphs(&blocks("a < b and **c")), vec!["a < b and **c"]);
}
