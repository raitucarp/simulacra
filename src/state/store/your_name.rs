//! "What should we call you?" (U-59): the primary profile comes with an example name; the
//! user gives it theirs (and, if they like, a handle) on first run or from Settings. A name the
//! user already changed is never overwritten: the tour asks only while the example one is set.

use super::AppState;
use crate::domain::{Profile, ProfileRole};
use crate::error::Result;
use crate::state::forge::{identity_issues, suggest_handle, ValidationIssue};
use crate::state::seed::seed_profiles;

/// The example primary profile a new vault starts with.
fn seed_primary() -> Option<Profile> {
    seed_profiles().into_iter().find(|profile| profile.role == ProfileRole::UserPrimary)
}

impl AppState {
    /// The user's own (primary) profile.
    pub fn primary_profile(&self) -> Option<&Profile> {
        self.user_profiles.iter().find(|profile| profile.role == ProfileRole::UserPrimary)
    }

    /// Whether the primary profile still has the example name it came with.
    pub fn needs_your_name(&self) -> bool {
        let seed = seed_primary();
        self.primary_profile().is_some_and(|primary| seed.is_some_and(|seed| seed.id == primary.id && seed.name == primary.name))
    }

    /// Whether the primary profile still has the example handle it came with.
    pub fn has_example_handle(&self) -> bool {
        let seed = seed_primary();
        self.primary_profile().is_some_and(|primary| seed.is_some_and(|seed| seed.handle == primary.handle))
    }

    /// The primary profile named `name` with `handle`; a blank handle keeps the current one,
    /// unless that is still the example one, which is then made from the name.
    pub fn named_primary(&self, name: &str, handle: &str) -> Option<Profile> {
        let example = self.has_example_handle();
        let primary = self.primary_profile()?;
        let handle = match handle.trim() {
            "" if example => suggest_handle(name, &primary.id, &self.user_profiles),
            "" => primary.handle.clone(),
            typed => typed.to_string(),
        };
        Some(Profile { name: name.trim().to_string(), handle, ..primary.clone() })
    }

    /// Gives the primary profile `name` and `handle` (see [`Self::named_primary`]), checked
    /// like a profile edit; what is wrong when it is refused (nothing is changed then).
    pub fn set_your_name(&mut self, name: &str, handle: &str) -> std::result::Result<Profile, Vec<ValidationIssue>> {
        let Some(named) = self.named_primary(name, handle) else { return Err(Vec::new()) };
        let issues = identity_issues(&named, &self.user_profiles);
        if !issues.is_empty() {
            return Err(issues);
        }
        self.save_your_name(named.clone()).map_err(|_| Vec::new())?;
        Ok(named)
    }

    fn save_your_name(&mut self, mut named: Profile) -> Result<()> {
        named.avatar_initial.clear(); // the initial follows the new name
        self.update_profile(named)
    }
}
