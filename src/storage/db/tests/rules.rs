//! Rules (if-then posts): the v12 runs table, saving and replacing runs, forgetting a rule's
//! runs, and rule posts keeping their rule.

use crate::domain::post::PostKind;
use crate::domain::rules::{Actor, Condition, Happening, RuleAction, RuleLimits, RuleRun, RuleScope, RuleSpec, Trigger, UndoStep};
use crate::domain::{Post, PostId};
use crate::storage::db::versions::LATEST_VERSION;
use crate::storage::db::Database;

fn run(id: &str, rule: &str, hour: i8) -> RuleRun {
    RuleRun {
        id: id.to_string(),
        rule: PostId::new(rule),
        post: Some(PostId::new("p")),
        at: crate::time::utc(2026, 12, 5, hour, 0, 0),
        happening: Happening::Tagged("draft".into()),
        done: vec![RuleAction::Archive],
        skipped: Vec::new(),
        undo: vec![UndoStep::Unarchive(PostId::new("p"))],
        undone: false,
    }
}

#[test]
fn runs_are_kept_oldest_first_replaced_by_id_and_forgotten_with_their_rule() {
    let db = Database::in_memory().expect("db");
    db.save_rule_run(&run("b", "r1", 11)).expect("save");
    db.save_rule_run(&run("a", "r1", 9)).expect("save");
    db.save_rule_run(&run("c", "r2", 10)).expect("save");
    let undone = RuleRun { undone: true, ..run("a", "r1", 9) };
    db.save_rule_run(&undone).expect("replace");
    let runs = db.load_rule_runs().expect("load");
    assert_eq!(runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
    assert_eq!(runs[0], undone);
    db.delete_rule_runs(&PostId::new("r1")).expect("forget");
    assert_eq!(db.load_rule_runs().expect("load").len(), 1);
}

#[test]
fn an_older_vault_gains_the_runs_table() {
    let db = Database::in_memory().expect("db");
    db.conn.execute_batch("DROP TABLE rule_runs; PRAGMA user_version = 11;").expect("an old vault");
    db.init_schema().expect("migrates");
    assert_eq!(db.schema_version().expect("version"), LATEST_VERSION);
    assert!(db.load_rule_runs().expect("load").is_empty());
}

#[test]
fn a_rule_post_comes_back_with_its_rule() {
    let db = Database::in_memory().expect("db");
    let spec = RuleSpec { scope: RuleScope::Matching, when: Trigger::Tagged { tag: "draft".into() }, conditions: vec![Condition::Author(Actor::Me)], then: vec![RuleAction::File { collection: "Drafts".into() }], enabled: true, limits: RuleLimits::default(), recipe: Some("drafts_shelf".into()) };
    let mut post = Post::create_with_attachments("rule_1", "net", "me", "When I tag #draft, file it in Drafts", None, None, None, None, None).expect("post");
    post.kind = PostKind::Rule(Box::new(spec));
    db.save_post(&post).expect("save");
    let loaded = db.load_posts().expect("load");
    assert_eq!(loaded.iter().find(|p| p.id == post.id).map(|p| &p.kind), Some(&post.kind));
}
