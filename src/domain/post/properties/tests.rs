use super::table::{build_table, TableSpec};
use super::*;
use crate::domain::data::history::SemVer;
use crate::domain::post::PostExtras;
use crate::domain::{Post, PostId};

fn id(text: &str) -> PostId {
    PostId::new(text)
}

fn prop(key: &str, value: &str) -> PostProperty {
    PostProperty::new(key, id(value))
}

fn post(text: &str, content: &str, properties: Vec<PostProperty>) -> Post {
    let mut post = Post::create(text, "net", "user_main", content).expect("a post");
    post.extras.properties = properties;
    post
}

#[test]
fn extras_read_properties_leniently() {
    let json = r#"{"properties":[{"key":" Inspired_By ","value":"p2","pinned_version":"1.2.0","note":"the spark"},{"key":"","value":"p3"},{"value":"p4"},7,{"key":"next","value":"p5","pinned_version":"oops"}],"annotations":"not a list"}"#;
    let extras: PostExtras = serde_json::from_str(json).expect("extras read despite bad entries");
    assert_eq!(extras.properties.len(), 2, "the keyless, valueless and non-object entries are dropped");
    assert_eq!(extras.properties[0].key, "inspired by");
    assert_eq!(extras.properties[0].pinned_version, Some(SemVer::new(1, 2, 0)));
    assert_eq!(extras.properties[0].note.as_deref(), Some("the spark"));
    assert_eq!(extras.properties[1].pinned_version, Some(SemVer::ORIGINAL), "a malformed version reads as the original");
    assert!(extras.annotations.is_empty());
    let back: PostExtras = serde_json::from_str(&serde_json::to_string(&extras).expect("json")).expect("round trip");
    assert_eq!(back, extras);
    assert_eq!(serde_json::to_string(&PostExtras::default()).expect("json"), "{}", "no properties, nothing stored");
    let odd: PostExtras = serde_json::from_str(r#"{"properties":{"key":"x"},"mood":"calm"}"#).expect("a non-list reads as none");
    assert!(odd.properties.is_empty() && odd.mood.as_deref() == Some("calm"));
}

#[test]
fn properties_are_not_details_behind_the_post() {
    let extras = PostExtras { properties: vec![prop("source", "p2")], annotations: vec![prop("next", "p3")], ..PostExtras::default() };
    assert!(!extras.is_empty() && !extras.has_details());
}

#[test]
fn add_remove_and_reorder() {
    let owner = id("p1");
    let mut list = Vec::new();
    apply_edit(&mut list, &PropertyEdit::Add(prop("Source", "p2")), &owner).expect("added");
    apply_edit(&mut list, &PropertyEdit::Add(prop("source", "p3")), &owner).expect("a second value of one key");
    apply_edit(&mut list, &PropertyEdit::Add(prop("next", "p4").with_note("  then this ")), &owner).expect("added");
    assert_eq!(list.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["source", "source", "next"]);
    assert_eq!(list[2].note.as_deref(), Some("then this"));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Add(prop("SOURCE", "p2")), &owner), Err(PropertyProblem::Duplicate));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Add(prop("next", "p1")), &owner), Err(PropertyProblem::SelfReference));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Add(prop("  ", "p9")), &owner), Err(PropertyProblem::EmptyKey));
    let long = prop("note", "p9").with_note(&"x".repeat(MAX_NOTE_CHARS + 1));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Add(long), &owner), Err(PropertyProblem::NoteTooLong));
    apply_edit(&mut list, &PropertyEdit::Move { from: 2, to: 0 }, &owner).expect("moved");
    assert_eq!(list[0].key, "next");
    apply_edit(&mut list, &PropertyEdit::Remove(1), &owner).expect("removed");
    assert_eq!(list.iter().map(|p| p.value.as_str()).collect::<Vec<_>>(), ["p4", "p3"]);
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Remove(5), &owner), Err(PropertyProblem::NoSuchEntry));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Move { from: 0, to: 9 }, &owner), Err(PropertyProblem::NoSuchEntry));
    apply_edit(&mut list, &PropertyEdit::Replace(1, prop("source", "p3").pinned(SemVer::new(2, 0, 0))), &owner).expect("the same entry may be replaced");
    assert_eq!(list[1].pinned_version, Some(SemVer::new(2, 0, 0)));
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Replace(1, prop("next", "p4")), &owner), Err(PropertyProblem::Duplicate));
}

#[test]
fn a_list_holds_at_most_the_limit() {
    let owner = id("p0");
    let mut list: Vec<PostProperty> = (0..MAX_PROPERTIES).map(|n| prop("see also", &format!("p{}", n + 1))).collect();
    assert_eq!(apply_edit(&mut list, &PropertyEdit::Add(prop("next", "q")), &owner), Err(PropertyProblem::TooMany));
}

#[test]
fn keys_are_cleaned_and_suggested() {
    assert_eq!(clean_key("  Part_of  the-WHOLE "), "part of the whole");
    assert_eq!(clean_key(&"k".repeat(60)).chars().count(), MAX_KEY_CHARS);
    assert!(key_matches("Inspired By", "inspired_by"));
    assert_eq!(starter_key("Inspired-by").map(|key| key.slug), Some("inspired_by"));
    assert!(starter_key("mentor").is_none());
    let used = ["mentor", "source", "mentor", "Mentor", "rebuttal"];
    let all = suggest_keys(used, "", 20);
    assert_eq!(&all[..3], ["mentor", "rebuttal", "source"], "used keys first, the most used first");
    assert_eq!(all.len(), 3 + STARTER_KEYS.len() - 1, "starters follow, without repeating a used one");
    assert_eq!(suggest_keys(used, "re", 20), ["rebuttal", "inspired by", "previous"]);
    assert_eq!(suggest_keys(used, "", 2).len(), 2);
}

#[test]
fn edges_of_a_set_of_posts() {
    let a = post("a", "Alpha", vec![prop("source", "b"), prop("next", "c"), prop("source", "b")]);
    let mut b = post("b", "Beta", vec![prop("see also", "outside")]);
    b.extras.annotations = vec![prop("counterargument", "a")];
    let all = property_edges([&a, &b], false);
    assert_eq!(all.len(), 4, "a repeated edge counts once");
    let among = property_edges([&a, &b], true);
    let keys: Vec<(&str, &str, &str)> = among.iter().map(|e| (e.from.as_str(), e.key.as_str(), e.to.as_str())).collect();
    assert_eq!(keys, [("a", "source", "b"), ("b", "counterargument", "a")]);
    assert_eq!(properties_of(&b).iter().filter(|shown| shown.annotation).count(), 1);
}

#[test]
fn the_table_picks_sorts_and_filters() {
    let posts = [
        post("r1", "One", vec![prop("source", "t_zeta"), prop("next", "t_alpha")]),
        post("r2", "Two", vec![prop("source", "t_alpha")]),
        post("r3", "Three", vec![prop("example", "t_mid")]),
        post("r4", "Four", vec![prop("source", "t_mid"), prop("source", "t_zeta")]),
    ];
    let refs: Vec<&Post> = posts.iter().collect();
    let title = |target: &PostId| target.as_str().trim_start_matches("t_").to_string();
    let rows = |table: &table::PropertyTable| table.rows.iter().map(|row| row.post.as_str().to_string()).collect::<Vec<_>>();
    let plain = build_table(&refs, &TableSpec::default(), title);
    assert_eq!(plain.columns, ["source", "example", "next"], "the most used key first");
    assert_eq!(plain.rows[3].cells[0].len(), 2, "a cell holds every value of its key");
    let ascending = TableSpec::default().sorted_by("source");
    assert_eq!(rows(&build_table(&refs, &ascending, title)), ["r2", "r4", "r1", "r3"], "by the first target's title, empty cells last");
    let descending = ascending.sorted_by("source");
    assert_eq!(rows(&build_table(&refs, &descending, title)), ["r1", "r4", "r2", "r3"]);
    assert!(descending.sorted_by("source").sort.is_none(), "a third click stops sorting");
    let picked = TableSpec::default().toggled_column("next", &plain.columns);
    assert_eq!(build_table(&refs, &picked, title).columns, ["source", "example"]);
    let only = TableSpec::default().filtered_by("example");
    assert_eq!(rows(&build_table(&refs, &only, title)), ["r3"]);
    let words = TableSpec { filter: Some(table::TableFilter { key: "source".into(), words: "ZET".into() }), ..TableSpec::default() };
    assert_eq!(rows(&build_table(&refs, &words, title)), ["r1", "r4"]);
    assert!(only.filtered_by("example").filter.is_none());
}
