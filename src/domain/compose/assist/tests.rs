use super::*;

fn trigger(text: &str) -> Option<Trigger> {
    let caret = text.find('|').expect("a caret");
    trigger_at(&text.replace('|', ""), caret)
}

fn candidate(kind: TriggerKind, insert: &str, title: &str) -> Candidate {
    Candidate { kind, insert: insert.into(), title: title.into(), detail: String::new(), keys: Vec::new(), avatar: None }
}

#[test]
fn a_sigil_starting_a_word_opens_a_trigger_with_what_follows_it() {
    let at = trigger("hi @ad|").unwrap();
    assert_eq!((at.kind, at.range, at.query.as_str()), (TriggerKind::Mention, 3..6, "ad"));
    let tag = trigger("#|").unwrap();
    assert_eq!((tag.kind, tag.range, tag.query.as_str()), (TriggerKind::Hashtag, 0..1, ""));
    assert_eq!(trigger("(#ru|").unwrap().query, "ru");
}

#[test]
fn a_sigil_inside_a_word_or_after_a_space_is_no_trigger() {
    assert_eq!(trigger("mail me@ex|"), None);
    assert_eq!(trigger("## heading|"), None);
    assert_eq!(trigger("@ada and|"), None);
    assert_eq!(trigger("@ada |"), None);
}

#[test]
fn the_word_under_the_caret_is_replaced_whole() {
    let at = trigger("@ad|a rest").unwrap();
    assert_eq!((at.range, at.query.as_str()), (0..4, "ad"));
}

#[test]
fn an_open_wikilink_is_a_link_trigger_until_it_is_closed() {
    let link = trigger("see [[first th|").unwrap();
    assert_eq!((link.kind, link.range, link.query.as_str()), (TriggerKind::Link, 4..14, "first th"));
    assert_eq!(trigger("see [[|]]").unwrap().range, 4..8);
    assert_eq!(trigger("see [[done]] and|"), None);
    assert_eq!(trigger("[[across\nlines|"), None);
}

#[test]
fn a_pick_replaces_the_trigger_and_leaves_a_space_after_it() {
    let text = "hi @ad";
    let at = trigger_at(text, text.len()).unwrap();
    assert_eq!(completion(text, &at, "@ada"), (3..6, "@ada ".to_string()));
    let text = "hi @ad there";
    let at = trigger_at(text, 6).unwrap();
    assert_eq!(completion(text, &at, "@ada"), (3..6, "@ada".to_string()));
}

#[test]
fn finished_tokens_are_found_and_code_holds_none() {
    let spans = live_spans("Hi @ada, see #Rust! and [[post_1]] `#no` ```\n@no\n``` a@b.c ##x");
    let found: Vec<_> = spans.iter().map(|span| (span.kind, span.target.as_str())).collect();
    assert_eq!(found, [(TriggerKind::Mention, "ada"), (TriggerKind::Hashtag, "Rust"), (TriggerKind::Link, "post_1")]);
    assert_eq!(spans[0].range, 3..7);
    assert_eq!(spans[2].range, 24..34);
}

#[test]
fn a_tag_stops_at_a_doubled_underscore_and_trailing_joiners() {
    let spans = live_spans("#deep__work #snake_case_ #a-b");
    let tags: Vec<_> = spans.iter().map(|span| span.target.as_str()).collect();
    assert_eq!(tags, ["deep", "snake_case", "a-b"]);
}

#[test]
fn the_token_being_typed_is_not_settled_until_the_caret_leaves_it() {
    let text = "#one #two";
    assert_eq!(settled_spans(text, &[text.len()]).len(), 1);
    assert_eq!(settled_spans(text, &[0]).len(), 2);
    assert_eq!(settled_spans(text, &[4]).len(), 1);
}

#[test]
fn ranking_puts_exact_then_prefix_then_word_then_contains() {
    let pool = [
        candidate(TriggerKind::Mention, "@zed", "Lazed Ada"),
        candidate(TriggerKind::Mention, "@bob", "Ada Bob"),
        candidate(TriggerKind::Mention, "@adam", "Adam"),
        candidate(TriggerKind::Mention, "@ada", "Ada"),
        candidate(TriggerKind::Mention, "@cy", "Cy"),
    ];
    let order: Vec<_> = rank(&pool, "ada").into_iter().map(|c| c.insert).collect();
    assert_eq!(order, ["@ada", "@bob", "@adam", "@zed"]);
    assert_eq!(rank(&pool, "").len(), pool.len());
    assert!(rank(&pool, "nobody").is_empty());
}

#[test]
fn ranking_keeps_at_most_a_popover_of_rows() {
    let pool: Vec<_> = (0..20).map(|n| candidate(TriggerKind::Hashtag, &format!("#t{n}"), &format!("#t{n}"))).collect();
    assert_eq!(rank(&pool, "t").len(), MAX_CANDIDATES);
}
