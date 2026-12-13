//! v15 (U-60): likes per profile. Before, a post kept one "liked" flag (`posts.is_liked`) and
//! one "reposted" flag (`posts.is_reposted`) whoever the user was writing as. A like is now a
//! `post_reactions` row of the profile that gave it (see [`crate::domain::reaction::LIKE`]),
//! and whether a persona reposted a post is read from its reposts. The old likes become likes
//! of the primary profile, in the vault and in the Trash, and both flags are cleared.

use super::{collect_rows, db_err, Database};
use crate::domain::reaction::LIKE;
use crate::domain::ProfileRole;
use crate::error::Result;
use rusqlite::params;
use serde_json::{json, Value};

/// v15: likes are kept per profile.
pub(super) const LIKES_VERSION: i64 = 15;

/// The old likes, as likes of profile `?1` given when the post was written.
const CARRY_LIKES: &str = "INSERT OR IGNORE INTO post_reactions (post_id, profile_id, emoji, count, updated_at) SELECT id, ?1, ?2, 1, created_at FROM posts WHERE is_liked != 0";
const CLEAR_FLAGS: &str = "UPDATE posts SET is_liked = 0, is_reposted = 0 WHERE is_liked != 0 OR is_reposted != 0";
const SELECT_TRASH: &str = "SELECT id, payload_json FROM trash";
const UPDATE_TRASH: &str = "UPDATE trash SET payload_json = ?1 WHERE id = ?2";

impl Database {
    /// v14 → v15: the old likes go to the primary profile; a vault without one keeps its
    /// flags, which nothing reads any more.
    pub(super) fn migrate_likes_per_profile(&self) -> Result<()> {
        let Some(primary) = self.load_profiles()?.into_iter().find(|profile| profile.role == ProfileRole::UserPrimary) else { return Ok(()) };
        let primary = primary.id.to_string();
        self.conn.execute(CARRY_LIKES, params![primary, LIKE]).map_err(db_err)?;
        self.conn.execute(CLEAR_FLAGS, []).map_err(db_err)?;
        self.carry_trashed_likes(&primary)
    }

    /// Posts in the Trash keep their old flag in their JSON: it becomes a like row beside them.
    fn carry_trashed_likes(&self, primary: &str) -> Result<()> {
        let mut stmt = self.conn.prepare(SELECT_TRASH).map_err(db_err)?;
        let rows = collect_rows(stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).map_err(db_err)?)?;
        for (id, raw) in rows {
            let Ok(mut payload) = serde_json::from_str::<Value>(&raw) else { continue };
            if carry_likes(&mut payload, primary) {
                self.conn.execute(UPDATE_TRASH, params![payload.to_string(), id]).map_err(db_err)?;
            }
        }
        Ok(())
    }
}

/// Adds a like row of `primary` for every post of `payload` (a trashed post, or a network's
/// bundle) flagged as liked; whether any was added.
fn carry_likes(payload: &mut Value, primary: &str) -> bool {
    let holder = match payload.get("bundle").is_some() {
        true => &mut payload["bundle"],
        false => payload,
    };
    let liked: Vec<(Value, Value)> = holder["posts"]
        .as_array()
        .map(|posts| posts.iter().filter(|post| post["is_liked"] == Value::Bool(true)).map(|post| (post["id"].clone(), post["created_at"].clone())).collect())
        .unwrap_or_default();
    let Some(reactions) = holder.get_mut("reactions").and_then(Value::as_array_mut) else { return false };
    for (post, at) in &liked {
        reactions.push(json!({ "post_id": post, "profile_id": primary, "emoji": LIKE, "count": 1, "updated_at": at }));
    }
    !liked.is_empty()
}

#[cfg(test)]
mod tests {
    use super::carry_likes;
    use serde_json::json;

    #[test]
    fn a_trashed_liked_post_gets_a_like_of_the_primary_profile() {
        let mut post = json!({ "kind": "post", "posts": [{ "id": "p1", "created_at": "2026-01-01T00:00:00Z", "is_liked": true }, { "id": "p2", "is_liked": false }], "reactions": [] });
        assert!(carry_likes(&mut post, "me"));
        assert_eq!(post["reactions"][0]["profile_id"], "me");
        assert_eq!(post["reactions"].as_array().map(Vec::len), Some(1));
        let mut network = json!({ "kind": "network", "bundle": { "posts": [{ "id": "p3", "is_liked": true }], "reactions": [] } });
        assert!(carry_likes(&mut network, "me"));
        assert_eq!(network["bundle"]["reactions"][0]["post_id"], "p3");
        let mut document = json!({ "kind": "document", "document": {} });
        assert!(!carry_likes(&mut document, "me"));
    }
}
