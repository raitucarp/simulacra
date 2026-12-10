use super::monogram_tint;
use crate::domain::post::Tint;
use std::collections::BTreeSet;

#[test]
fn a_profile_keeps_its_hue() {
    assert_eq!(monogram_tint("profile-42"), monogram_tint("profile-42"));
}

#[test]
fn many_profiles_spread_over_every_hue() {
    let used: BTreeSet<&str> = (0..60).map(|n| monogram_tint(&format!("agent-{n}")).key()).collect();
    assert_eq!(used.len(), Tint::ALL.len(), "hues used: {used:?}");
}
