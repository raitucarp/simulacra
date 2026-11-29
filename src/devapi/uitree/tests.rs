use super::*;
use crate::devapi::error::ErrorKind;
use serde_json::json;

fn node(path: &str, bounds: (f64, f64, f64, f64)) -> Node {
    let segments = split_path(path);
    let stable = segments.iter().filter(|s| !s.starts_with("view-")).cloned().collect();
    Node { segments, stable, visible: true, bounds, ..Default::default() }
}

fn sample() -> Vec<Node> {
    let mut card = node("view-1/feed/post-card:post_3", (0.0, 100.0, 400.0, 80.0));
    card.text = "Hello world Reply".into();
    let mut overflow = node("view-1/feed/post-card:post_3/header/overflow", (380.0, 104.0, 16.0, 16.0));
    overflow.role = Some("button".into());
    overflow.label = Some("More actions".into());
    let mut reply = node("view-1/feed/post-card:post_3/actions/reply", (10.0, 160.0, 40.0, 16.0));
    reply.role = Some("button".into());
    reply.text = "Reply".into();
    let mut other = node("view-1/feed/post-card:post_4/header/overflow", (380.0, 204.0, 16.0, 16.0));
    other.role = Some("button".into());
    let mut hidden = node("view-1/menu/item", (0.0, 0.0, 10.0, 10.0));
    hidden.visible = false;
    let mut nodes = vec![other, reply, overflow, card, hidden];
    sort_nodes(&mut nodes);
    nodes
}

fn query(target: &str) -> ElementQuery {
    ElementQuery { target: split_path(target), ..Default::default() }
}

#[test]
fn selectors_match_segments_in_order_with_the_last_one_last() {
    let nodes = sample();
    let found = search(&nodes, &query("post-card:post_3/overflow"), true);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path(), "view-1/feed/post-card:post_3/header/overflow");
    assert_eq!(search(&nodes, &query("overflow"), true).len(), 2);
    assert!(search(&nodes, &query("overflow/post-card:post_3"), true).is_empty());
}

#[test]
fn a_text_query_keeps_the_innermost_match() {
    let nodes = sample();
    let found = search(&nodes, &ElementQuery { text: Some("reply".into()), ..Default::default() }, true);
    assert_eq!(found.iter().map(|n| n.path()).collect::<Vec<_>>(), ["view-1/feed/post-card:post_3/actions/reply"]);
}

#[test]
fn targets_must_be_unique_visible_and_present() {
    let nodes = sample();
    let ambiguous = resolve_one(&nodes, &query("overflow")).expect_err("two match");
    assert_eq!(ambiguous.kind, ErrorKind::Ambiguous);
    assert_eq!(ambiguous.data.expect("candidates")["candidates"].as_array().map(Vec::len), Some(2));
    let second = resolve_one(&nodes, &ElementQuery { index: Some(1), ..query("overflow") }).expect("by index");
    assert!(second.path().contains("post_4"));
    assert_eq!(resolve_one(&nodes, &query("item")).expect_err("hidden").kind, ErrorKind::NotFound);
    assert_eq!(resolve_one(&nodes, &ElementQuery::default()).expect_err("empty").kind, ErrorKind::InvalidParams);
    let by_label = ElementQuery { label: Some("more".into()), role: Some("button".into()), ..Default::default() };
    assert!(resolve_one(&nodes, &by_label).is_ok());
}

#[test]
fn dumps_are_deterministic_and_leave_view_ids_out() {
    let nodes = sample();
    let mut renumbered = nodes.clone();
    for n in &mut renumbered {
        n.segments[0] = "view-99".into();
    }
    let a = dump(&nodes, true);
    assert_eq!(a, dump(&renumbered, true));
    let paths: Vec<&str> = a["elements"].as_array().expect("elements").iter().map(|e| e["path"].as_str().unwrap_or_default()).collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted);
    assert!(paths.iter().all(|p| !p.contains("view-")));
    assert_eq!(serde_json::to_string(&a).expect("text"), serde_json::to_string(&dump(&nodes, true)).expect("text"));
}

#[test]
fn diffs_list_missing_unexpected_and_changed_elements() {
    let nodes = sample();
    let expected = dump(&nodes, true);
    assert_eq!(diff(&expected, &expected, &[], 0.0)["equal"], true);
    let mut changed = nodes.clone();
    changed.retain(|n| !n.path().ends_with("actions/reply"));
    changed[0].bounds.0 += 2.0;
    changed.push(node("view-1/toast", (0.0, 0.0, 5.0, 5.0)));
    let result = diff(&expected, &dump(&changed, true), &[], 0.0);
    assert_eq!(result["equal"], false);
    assert_eq!(result["summary"], json!({ "missing": 1, "unexpected": 1, "changed": 1 }));
    let tolerant = diff(&expected, &dump(&changed, true), &["bounds".to_string()], 0.0);
    assert_eq!(tolerant["summary"]["changed"], 0);
    assert_eq!(diff(&expected, &dump(&changed, true), &[], 3.0)["summary"]["changed"], 0);
}

#[test]
fn paths_escape_slashes_inside_segments() {
    let segments = vec!["a/b".to_string(), "100%".to_string()];
    let joined = join_path(&segments);
    assert_eq!(joined, "a%2Fb/100%25");
    assert_eq!(split_path(&joined), segments);
}
