//! `fixtures.load`: named, deterministic demo data sets. A set is built in a database of its own
//! through the store's methods (never SQL), on top of the first-run seed and dated relative to
//! one moment, then copied over the live vault the way a snapshot restore is. What the vault
//! held before the first load is kept beside it. Loading the same set twice leaves the same vault.
//!
//! The data is JSON under `assets/fixtures/`: the stored records themselves, with every date
//! written relative to that moment (see [`dates`]).

mod alchemy; // the bench
mod busy;
mod canvas; // research canvases
mod dates;
mod posts;
mod practice;
mod records;
mod review;
mod rules;
mod touches;

#[cfg(test)]
mod tests;

use crate::agent::credentials::{Credential, CredentialKind, CredentialStore};
use crate::agent::{LlmProvider, LlmSettings};
use crate::error::{AppError, Result};
use crate::state::AppState;
use crate::storage::{Database, SettingKey, Vault};
use jiff::Timestamp;
use std::path::{Path, PathBuf};

/// The sets: the demo (a season of philosophy notes), the same with far more of everything,
/// a vault with nothing written in it yet, and the demo with more for one guide each.
pub const NAMES: &[&str] = &["demo", "busy", "empty", "rules", "canvas", "alchemy"];

/// The preferences every set starts with: no guide, notice or motion in the way.
const PREFERENCES: &str = r#"{"appearance": {"reduced_motion": true, "guides": false}, "journey": {"xp_toasts": false, "celebrations": false},
    "notifications": {"due_reminders": false}}"#;
/// The engine shown as set up: an address nothing listens on and a key that opens nothing.
const ENGINE: &str = "http://127.0.0.1:8765/v1/chat/completions";
const ENGINE_KEY: &str = "local-stub-not-a-secret";
const ENGINE_MODEL: &str = "stub-thinker";
const ENGINE_LABEL: &str = "Local engine";
const ENGINE_ID: &str = "cred_localstub";
/// The picture of the demo's time capsule, and where the vault keeps it.
const PICTURE: &[u8] = include_bytes!("../../../assets/fixtures/demo-capsule-sky.png");
const PICTURE_PATH: &str = "media/attachments/demo-capsule-sky.png";
const DATABASE: &str = "fixture.db";
/// The copy of the live database kept before a set first replaces it.
const KEPT: &str = "before-fixture.db";

fn failed(err: impl std::fmt::Display) -> AppError {
    AppError::DatabaseError(err.to_string())
}

/// Replaces everything in `vault` with the set `name` as of `now`. Returns where what it held
/// before the first load is kept.
pub fn install(vault: &Vault, name: &str, now: Timestamp) -> Result<PathBuf> {
    let live = PathBuf::from(vault.path());
    let folder = live.parent().filter(|dir| dir.is_dir()).ok_or_else(|| failed("the vault has no folder"))?;
    let scratch = std::env::temp_dir().join(format!("simulacra-fixture-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&scratch).map_err(failed)?;
    let kept = folder.join(KEPT);
    let copy = if kept.exists() { scratch.join(KEPT) } else { kept.clone() };
    let installed = build(name, now, &scratch.join(DATABASE)).and_then(|()| {
        write_picture(folder)?;
        vault.restore_database(scratch.join(DATABASE), copy)
    });
    let _ = std::fs::remove_dir_all(&scratch);
    installed.map(|()| kept)
}

/// Builds the set `name` as of `now` in a new database at `path`.
pub fn build(name: &str, now: Timestamp, path: &Path) -> Result<()> {
    crate::time::with_now(now, || {
        let vault = Vault::spawn(Database::open(path)?)?;
        let mut state = AppState::from_vault(Ok(vault.clone()));
        if let Some(err) = state.load_error.take() {
            return Err(err);
        }
        match name {
            "demo" => demo(&mut state, &vault, now)?,
            "busy" => {
                demo(&mut state, &vault, now)?;
                busy::add(&mut state, &vault, now)?;
            }
            "empty" => clear(&mut state)?,
            "rules" => {
                demo(&mut state, &vault, now)?;
                rules::add(&mut state, now)?;
            }
            "canvas" | "alchemy" => {
                demo(&mut state, &vault, now)?;
                canvas::extend(&mut state)?;
                if name == "alchemy" {
                    alchemy::add(&mut state, now)?;
                }
            }
            other => return Err(failed(format!("no fixture `{other}`; one of {}", NAMES.join(", ")))),
        }
        settings(&mut state, &vault)?;
        vault.flush()
    })
}

/// The demo set.
fn demo(state: &mut AppState, vault: &Vault, now: Timestamp) -> Result<()> {
    posts::add(state, now)?;
    canvas::add(state, now)?;
    practice::add(state, vault, now)?;
    records::add(vault, now)
}

/// Takes the seed's posts, documents and agents away; the networks and personas stay.
fn clear(state: &mut AppState) -> Result<()> {
    let posts: Vec<_> = state.posts().iter().map(|post| post.id.clone()).collect();
    posts.iter().try_for_each(|id| state.delete_post(id))?;
    let documents: Vec<String> = state.documents().iter().map(|doc| doc.id.clone()).collect();
    documents.iter().try_for_each(|id| state.delete_document(id))?;
    let agents: Vec<_> = state.user_profiles.iter().filter(|profile| !profile.is_human_persona()).map(|profile| profile.id.clone()).collect();
    agents.iter().try_for_each(|id| state.delete_profile(id))
}

/// Quiet preferences, agents that do not post by themselves, and the welcome done.
fn settings(state: &mut AppState, vault: &Vault) -> Result<()> {
    let mut preferences = serde_json::to_value(state.preferences()).map_err(failed)?;
    super::merge::merge_patch(&mut preferences, serde_json::from_str(PREFERENCES).map_err(failed)?);
    state.update_preferences(serde_json::from_value(preferences).map_err(failed)?);
    state.set_scheduler_enabled(false);
    engine(state);
    let reviewed = crate::time::local_now().date().to_string();
    vault.set_setting(SettingKey::MigrationReviewed, &reviewed)?;
    vault.set_setting(SettingKey::OnboardingDone, "true")
}

/// An AI engine that looks set up, so screens show themselves instead of asking for a key.
fn engine(state: &mut AppState) {
    let (key, endpoint) = (ENGINE_KEY.to_string(), ENGINE.to_string());
    let credential = Credential { id: ENGINE_ID.into(), kind: CredentialKind::Custom, label: ENGINE_LABEL.into(), secret: key.clone(), endpoint: endpoint.clone() };
    state.update_credentials(CredentialStore { items: vec![credential] });
    state.update_llm_settings(LlmSettings { provider: LlmProvider::Custom, api_key: key, model: ENGINE_MODEL.into(), custom_endpoint: endpoint, ..LlmSettings::default() });
}

fn write_picture(folder: &Path) -> Result<()> {
    let picture = folder.join(PICTURE_PATH);
    std::fs::create_dir_all(picture.parent().unwrap_or(folder)).map_err(failed)?;
    std::fs::write(picture, PICTURE).map_err(failed)
}
