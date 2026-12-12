//! U-15, U-17: what AI had a hand in a post survives a reload; posts stored before it was kept
//! (extras without it) and a record this version cannot read load as "not recorded", keeping
//! the rest of their extras.

use crate::domain::post::{AiAsk, MadeWithAi, ModelRef};
use crate::domain::{Post, ProfileId};
use crate::storage::db::Database;

fn made() -> MadeWithAi {
    MadeWithAi::of(AiAsk::Verdict).by(Some(ProfileId::new("agent_ada"))).on(Some(ModelRef::new("Gemini", "gemini-2.5-flash")))
}

#[test]
fn the_record_reloads_with_the_post() {
    let db = Database::in_memory().unwrap();
    let mut post = Post::create("p1", "net1", "u1", "Verdict: the motion carries").unwrap();
    post.extras.made = Some(Box::new(made()));
    db.save_post(&post).unwrap();
    let loaded = &db.load_posts().unwrap()[0];
    assert_eq!(loaded.extras.made.as_deref(), Some(&made()));
}

#[test]
fn rows_stored_before_the_record_load_without_it() {
    let db = Database::in_memory().unwrap();
    db.save_post(&Post::create("p1", "net1", "u1", "an older reply").unwrap()).unwrap();
    db.conn.execute(r#"UPDATE posts SET extras_json = '{"mood":"calm"}'"#, []).unwrap();
    let loaded = &db.load_posts().unwrap()[0];
    assert_eq!((loaded.extras.made.is_none(), loaded.extras.mood.as_deref()), (true, Some("calm")));
}

#[test]
fn a_record_this_version_cannot_read_is_dropped_alone() {
    let db = Database::in_memory().unwrap();
    db.save_post(&Post::create("p1", "net1", "u1", "a reply").unwrap()).unwrap();
    db.conn.execute(r#"UPDATE posts SET extras_json = '{"mood":"calm","made":{"asked":{"kind":"dream"}}}'"#, []).unwrap();
    let loaded = &db.load_posts().unwrap()[0];
    assert_eq!((loaded.extras.made.is_none(), loaded.extras.mood.as_deref()), (true, Some("calm")));
}

#[test]
fn an_introduction_reloads_as_one() {
    let db = Database::in_memory().unwrap();
    let mut post = Post::create("p1", "net1", "agent_ada", "Hello, I am Ada.").unwrap();
    post.extras.made = Some(Box::new(MadeWithAi::of(AiAsk::Introduce).on(Some(ModelRef::new("OpenAI", "gpt-4o-mini")))));
    db.save_post(&post).unwrap();
    let loaded = &db.load_posts().unwrap()[0];
    assert_eq!(loaded.extras.made.as_deref().map(|made| &made.asked), Some(&AiAsk::Introduce), "P13: the introduction is kept as what was asked");
    assert!(!AiAsk::Introduce.can_ask_again(), "an introduction is written once");
}
