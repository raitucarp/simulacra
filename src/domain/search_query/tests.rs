use super::*;
use QueryFilter as F;

fn q(input: &str) -> PostQuery {
    parse_query(input)
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn day(y: i16, m: i8, d: i8) -> QueryDate {
    QueryDate::Day(jiff::civil::date(y, m, d))
}

#[test]
fn blank_input_is_an_empty_query() {
    assert!(q("").is_empty());
    assert!(q("   \t ").is_empty());
    assert!(!q("x").is_empty());
}

#[test]
fn plain_words_are_free_text() {
    let query = q("sourdough  starter\tnotes");
    assert_eq!(query.words, strings(&["sourdough", "starter", "notes"]));
    assert_eq!(query.text(), "sourdough starter notes");
}

#[test]
fn every_filter_key_is_read() {
    let query = q("from:sam kind:note symbol:task tint:amber has:image is:open before:2026-12-01 after:2026-01-31");
    let expected = vec![
        F::From("sam".into()),
        F::Kind("note".into()),
        F::Symbol("task".into()),
        F::Tint("amber".into()),
        F::Has(HasFilter::Image),
        F::Is(IsFilter::Open),
        F::Before(day(2026, 12, 1)),
        F::After(day(2026, 1, 31)),
    ];
    assert_eq!(query.filters, expected);
    assert!(query.words.is_empty());
}

#[test]
fn all_has_and_is_values_are_known() {
    let has = q("has:image has:file has:code has:todo").filters;
    let expected: Vec<_> = [HasFilter::Image, HasFilter::File, HasFilter::Code, HasFilter::Todo]
        .into_iter()
        .map(F::Has)
        .collect();
    assert_eq!(has, expected);
    let is = q("is:open is:done is:scheduled is:archived is:locked").filters;
    let states = [IsFilter::Open, IsFilter::Done, IsFilter::Scheduled, IsFilter::Archived, IsFilter::Locked];
    assert_eq!(is, states.into_iter().map(F::Is).collect::<Vec<_>>());
}

#[test]
fn keys_and_enum_values_ignore_case() {
    let query = q("FROM:Sam Has:IMAGE IS:Done");
    let expected = vec![F::From("Sam".into()), F::Has(HasFilter::Image), F::Is(IsFilter::Done)];
    assert_eq!(query.filters, expected, "free values keep their case");
}

#[test]
fn unknown_keys_and_values_stay_free_text() {
    let query = q("lang:rust has:video is:pinned from: https://example.com 10:30");
    let words = strings(&["lang:rust", "has:video", "is:pinned", "from:", "https://example.com", "10:30"]);
    assert_eq!(query.words, words);
    assert!(query.filters.is_empty());
}

#[test]
fn quoted_phrases_keep_their_spaces() {
    let query = q(r#"bread "starter recipe" crumb "  padded  ""#);
    assert_eq!(query.words, strings(&["bread", "crumb"]));
    assert_eq!(query.phrases, strings(&["starter recipe", "padded"]));
    assert_eq!(query.text(), "bread crumb starter recipe padded");
}

#[test]
fn unclosed_quote_runs_to_the_end_and_empty_quotes_vanish() {
    assert_eq!(q(r#"a "open phrase here"#).phrases, strings(&["open phrase here"]));
    assert!(q(r#""" """#).is_empty());
}

#[test]
fn curly_quotes_work_like_straight_ones() {
    assert_eq!(q("\u{201C}smart quotes\u{201D} x").phrases, strings(&["smart quotes"]));
}

#[test]
fn quoted_filter_values_may_contain_spaces() {
    let query = q(r#"from:"Sam Lee" tint:"deep blue""#);
    assert_eq!(query.filters, vec![F::From("Sam Lee".into()), F::Tint("deep blue".into())]);
}

#[test]
fn from_drops_the_mention_sigil() {
    assert_eq!(q("from:@sam").filters, vec![F::From("sam".into())]);
    assert_eq!(q("from:@").words, strings(&["from:@"]));
}

#[test]
fn negation_excludes_words_phrases_and_filters() {
    let query = q(r#"bread -burnt -"too salty" -from:bot -has:code -lang:x"#);
    assert_eq!(query.words, strings(&["bread"]));
    assert_eq!(query.excluded_words, strings(&["burnt", "lang:x"]));
    assert_eq!(query.excluded_phrases, strings(&["too salty"]));
    assert_eq!(query.excluded_filters, vec![F::From("bot".into()), F::Has(HasFilter::Code)]);
    assert!(query.filters.is_empty());
}

#[test]
fn lone_dash_and_inner_dashes_are_words() {
    let query = q("- well-known x-y");
    assert_eq!(query.words, strings(&["-", "well-known", "x-y"]));
    assert!(query.excluded_words.is_empty());
}

#[test]
fn dates_that_are_not_valid_days_stay_raw() {
    let query = q("before:yesterday after:2026-02-30 before:2026-1-5 after:20261201");
    let expected = vec![
        F::Before(QueryDate::Raw("yesterday".into())),
        F::After(QueryDate::Raw("2026-02-30".into())),
        F::Before(QueryDate::Raw("2026-1-5".into())),
        F::After(QueryDate::Raw("20261201".into())),
    ];
    assert_eq!(query.filters, expected);
}

#[test]
fn unicode_text_and_values_are_kept() {
    let query = q("パン tint:琥珀 \"焼き たて\" -焦げ");
    assert_eq!(query.words, strings(&["パン"]));
    assert_eq!(query.filters, vec![F::Tint("琥珀".into())]);
    assert_eq!(query.phrases, strings(&["焼き たて"]));
    assert_eq!(query.excluded_words, strings(&["焦げ"]));
}

#[test]
fn parse_matches_the_free_function() {
    assert_eq!(PostQuery::parse("a from:b"), q("a from:b"));
}

#[test]
fn a_query_written_back_parses_to_the_same_query() {
    for input in ["sourdough \"starter recipe\" from:\"Sam Lee\" has:image -burnt -\"too dark\" -is:archived", "before:2026-01-02 after:last-week tint:amber", "-", ""] {
        let parsed = q(input);
        assert_eq!(q(&parsed.to_text()), parsed, "{input}");
    }
    assert_eq!(q("rye from:sam has:image").to_text(), "rye from:sam has:image");
}

#[test]
fn filters_are_removed_and_toggled() {
    let query = q("rye has:image -from:bot");
    assert_eq!(query.without_filter(&F::Has(HasFilter::Image), false).to_text(), "rye -from:bot");
    assert_eq!(query.without_filter(&F::From("bot".into()), true).to_text(), "rye has:image");
    assert_eq!(query.toggled_filter(F::Is(IsFilter::Open)).to_text(), "rye has:image is:open -from:bot");
    assert_eq!(query.toggled_filter(F::Has(HasFilter::Image)).to_text(), "rye -from:bot");
    assert!(HasFilter::ALL.iter().all(|has| HasFilter::parse(has.key()) == Some(*has)));
    assert!(IsFilter::ALL.iter().all(|is| IsFilter::parse(is.key()) == Some(*is)));
}

// Q5: saved searches

use super::saved::{SavedSearches, MAX_SAVED_NAME_CHARS, MAX_SAVED_SEARCHES};

#[test]
fn saving_keeps_each_query_once_newest_first() {
    let mut saved = SavedSearches::default();
    assert!(saved.save("rye  has:image"));
    assert!(saved.save("from:sam"));
    assert!(!saved.save("from:sam"), "already the newest");
    assert!(saved.save(" rye has:image "), "moves to the front");
    let queries: Vec<&str> = saved.items.iter().map(|item| item.query.as_str()).collect();
    assert_eq!(queries, vec!["rye has:image", "from:sam"]);
    assert_eq!(saved.items[0].name, "rye has:image");
    assert!(!saved.save("   "), "a blank query is not saved");
    assert!(saved.contains("rye   has:image"));
}

#[test]
fn the_oldest_falls_off_and_names_are_clipped() {
    let mut saved = SavedSearches::default();
    for n in 0..=MAX_SAVED_SEARCHES {
        saved.save(&format!("query{n}"));
    }
    assert_eq!(saved.items.len(), MAX_SAVED_SEARCHES);
    assert!(!saved.contains("query0"));
    saved.save(&"x".repeat(MAX_SAVED_NAME_CHARS * 2));
    assert_eq!(saved.items[0].name.chars().count(), MAX_SAVED_NAME_CHARS);
    assert_eq!(saved.items[0].query.len(), MAX_SAVED_NAME_CHARS * 2, "the query itself is kept whole");
}

#[test]
fn renaming_forgetting_and_storing() {
    let mut saved = SavedSearches::default();
    saved.save("is:open has:todo");
    assert!(saved.rename("is:open has:todo", "  Open to-dos "));
    assert_eq!(saved.items[0].name, "Open to-dos");
    assert!(saved.rename("is:open has:todo", " "));
    assert_eq!(saved.items[0].name, "is:open has:todo", "a blank name falls back to the query");
    assert!(!saved.rename("missing", "x"));
    let restored = SavedSearches::from_json(&saved.to_json());
    assert_eq!(restored, saved);
    assert_eq!(SavedSearches::from_json("not json"), SavedSearches::default());
    assert_eq!(SavedSearches::from_json(r#"{"items":[{"query":"a"}],"future":1}"#).items[0].query, "a");
    assert!(saved.remove("is:open  has:todo"));
    assert!(!saved.remove("is:open has:todo"));
    assert!(saved.items.is_empty());
}

#[test]
fn prop_filters_read_a_key_and_title_words() {
    let prop = |key: &str, target: Option<&str>| QueryFilter::Prop(PropQuery { key: key.into(), target: target.map(str::to_string) });
    assert_eq!(parse_query("prop:Source").filters, vec![prop("source", None)]);
    assert_eq!(parse_query("prop:source=hard").filters, vec![prop("source", Some("hard"))]);
    assert_eq!(parse_query(r#"prop:"inspired by=hard problem""#).filters, vec![prop("inspired by", Some("hard problem"))]);
    assert_eq!(parse_query("prop:source= has:prop -prop:next").filters, vec![prop("source", None), QueryFilter::Has(HasFilter::Prop)]);
    assert_eq!(parse_query("-prop:next").excluded_filters, vec![prop("next", None)]);
    assert_eq!(parse_query("prop:=words").words, vec!["prop:=words".to_string()], "no key, no filter");
    let query = parse_query(r#"prop:"see also=the hard problem" sleep"#);
    assert_eq!(parse_query(&query.to_text()), query, "round-trips through text");
}
