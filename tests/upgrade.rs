//! Updating from the version before: a vault and a snapshot written by Simulacra 0.2.0
//! (`tests/fixtures/upgrade`, made with made-up data and the key `not-a-key`) open here, whole.

use simulacra::agent::LlmSettings;
use simulacra::state::AppState;
use simulacra::storage::data::open_snapshot;
use simulacra::storage::Database;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const FIXTURES: &str = "tests/fixtures/upgrade";
const PASSPHRASE: &str = "a long passphrase";
/// When the snapshot was made.
const SEALED_AT: i64 = 1_700_000_000;
/// The vault version of this build.
const NEW_VERSION: i64 = 13;
const POST: &str = "Written in 0.2.0 #Upgrade";
const REPLY: &str = "And answered there";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("simulacra-upgrade-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

/// Opens the vault at `path` twice (the second start changes nothing) and checks its contents.
fn opens_whole(path: &Path) {
    let first = AppState::with_db_path(path);
    assert!(first.load_error.is_none(), "{:?}", first.load_error);
    let posts = first.posts.len();
    let root = first.posts.iter().find(|post| post.content == POST).expect("the post");
    assert!(first.posts.iter().any(|post| post.content == REPLY && post.reply_to_id.as_ref() == Some(&root.id)), "its reply");
    drop(first);
    let second = AppState::with_db_path(path);
    assert!(second.load_error.is_none());
    assert_eq!(second.posts.len(), posts, "nothing is added or lost by the second start");
    drop(second);
    let db = Database::open(path).expect("opens");
    assert_eq!(db.schema_version().expect("a version"), NEW_VERSION);
    let llm = LlmSettings::load_from_db(&db);
    assert!(llm.has_api_key(), "the settings are kept");
    assert_eq!(llm.model, llm.provider.default_model(), "the retired model is replaced");
}

#[test]
fn a_vault_of_0_2_0_opens_whole_and_gets_the_journey() {
    let dir = scratch("vault");
    let path = dir.join("simulacra.db");
    std::fs::copy(Path::new(FIXTURES).join("vault-0.2.0.sqlite"), &path).expect("a copy");
    opens_whole(&path);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_snapshot_of_0_2_0_opens_verified() {
    let dir = scratch("snapshot");
    let staged = dir.join("staged.db");
    let file = Path::new(FIXTURES).join("vault-0.2.0.simsnap");
    let restore = open_snapshot(&file, &Zeroizing::new(PASSPHRASE.to_string()), &staged, &Default::default()).expect("opens");
    assert_eq!(restore.created_at, SEALED_AT);
    assert!(restore.summary.posts > 0);
    opens_whole(&staged);
    let _ = std::fs::remove_dir_all(dir);
}
