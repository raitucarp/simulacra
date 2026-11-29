//! The first-run tour: whether to offer it, and remembering that it was completed or skipped
//! (`SettingKey::OnboardingDone` in the `settings` table); and which guide cards were dismissed.

use super::AppState;
use crate::domain::ProfileId;
use crate::state::seed::seed_profiles;
use crate::storage::SettingKey;
use std::collections::{BTreeSet, HashSet};

/// A fresh vault has not finished the welcome yet.
const ONBOARDING_DONE_DEFAULT: bool = false;

/// Whether the welcome should open: never finished or skipped, and no thinker made yet.
pub fn needs_onboarding(done: bool, user_created_agents: usize) -> bool {
    !done && user_created_agents == 0
}

impl AppState {
    /// Whether the welcome was completed or skipped (persisted; `false` on a fresh vault).
    pub fn onboarding_done(&self) -> bool {
        self.db
            .as_ref()
            .and_then(|db| db.get_setting(SettingKey::OnboardingDone).ok().flatten())
            .and_then(|raw| raw.parse::<bool>().ok())
            .unwrap_or(ONBOARDING_DONE_DEFAULT)
    }

    /// Persists whether the welcome was completed or skipped.
    pub fn set_onboarding_done(&self, done: bool) {
        if let Some(ref db) = self.db {
            if let Err(e) = db.set_setting(SettingKey::OnboardingDone, &done.to_string()) {
                eprintln!("simulacra: failed to persist the onboarding flag: {e}");
            }
        }
    }

    /// Keys of the guide cards the user put away.
    pub fn dismissed_guides(&self) -> BTreeSet<String> {
        let raw = self.db.as_ref().and_then(|db| db.get_setting(SettingKey::GuidesDismissed).ok().flatten());
        raw.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
    }

    /// Remembers the guide cards the user put away.
    pub fn set_dismissed_guides(&self, keys: &BTreeSet<String>) {
        let Some(db) = self.db.as_ref() else { return };
        let saved = serde_json::to_string(keys).map_err(|e| e.to_string()).and_then(|json| db.set_setting(SettingKey::GuidesDismissed, &json).map_err(|e| e.to_string()));
        if let Err(e) = saved {
            eprintln!("simulacra: failed to persist the dismissed guides: {e}");
        }
    }

    /// Agents the user made: every agent that is not one of the seeded demo members.
    pub fn user_created_agents(&self) -> usize {
        let seeded: HashSet<ProfileId> = seed_profiles().into_iter().map(|profile| profile.id).collect();
        self.user_profiles.iter().filter(|profile| profile.is_agent() && !seeded.contains(&profile.id)).count()
    }

    /// Whether to open the welcome at startup.
    pub fn should_offer_onboarding(&self) -> bool {
        needs_onboarding(self.onboarding_done(), self.user_created_agents())
    }
}
