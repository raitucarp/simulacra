//! Agent from a description: tweak chips, panels and their diversity check, and the
//! offline "random but coherent" fallback.

use super::conjure::{ctx, keeper};
use super::*;
use crate::domain::archetype::ArchetypeClass;
use crate::state::forge::conjure::*;

#[test]
fn a_tweak_regenerates_only_the_fields_it_affects() {
    let spec = keeper();
    let prompt = tweak_prompt(&spec, &Tweak::Warmer);
    assert!(prompt.contains("You may change only these keys: agreeableness") && prompt.contains("Make them warmer"));
    assert!(prompt.contains("\"name\":\"Halvard Brine\""), "the current sheet goes along");
    let reply = r#"{"agreeableness": 62, "current_mood": "Mellow", "name": "Sunny Jim", "occupation": "Clown", "essence": "Softer now.", "age": 20}"#;
    let (warmer, changed) = tweak_from_reply(&spec, &Tweak::Warmer, reply, &ctx(&[])).expect("parses");
    let cfg = &warmer.profile().config;
    assert_eq!((cfg.agreeableness, cfg.current_mood.as_str(), warmer.essence.as_str()), (62, "Mellow", "Softer now."));
    assert_eq!((warmer.profile().name.as_str(), cfg.occupation.as_str(), cfg.age), ("Halvard Brine", "Retired lighthouse keeper", 71), "untouched");
    assert_eq!(warmer.sample_post, spec.sample_post, "kept when the reply leaves it out");
    let mut changed = changed;
    changed.sort();
    assert_eq!(changed, ["agreeableness", "current_mood", "essence"]);
}

#[test]
fn free_text_may_change_anything_and_still_repairs() {
    let spec = keeper();
    let reply = r#"{"name": "", "occupation": "Ferryman", "openness": 250}"#;
    let (tweaked, changed) = tweak_from_reply(&spec, &Tweak::Free("make him a ferryman".into()), reply, &ctx(&[])).expect("parses");
    assert_eq!(tweaked.profile().config.occupation, "Ferryman");
    assert_eq!(tweaked.profile().name, "Halvard Brine", "an empty name is ignored");
    assert!(changed.contains(&"occupation".to_string()) && changed.contains(&"openness".to_string()));
    assert!(validate(&tweaked.draft, &[]).is_empty());
}

#[test]
fn offline_tweaks_move_the_numbers_and_need_a_model_for_eras() {
    let spec = keeper();
    let (older, changed) = tweak_offline(&spec, &Tweak::Older, &ctx(&[])).expect("measurable");
    assert_eq!(older.profile().config.age, 86);
    assert!(changed.contains(&"age".to_string()));
    assert!(tweak_offline(&spec, &Tweak::DifferentEra, &ctx(&[])).is_none());
    assert!(tweak_offline(&spec, &Tweak::Free("x".into()), &ctx(&[])).is_none());
}

/// A panel reply of three identical sheets under one name.
const CLONES: &str = r#"{"panel": [
  {"name": "Ada Vane", "openness": 60, "conscientiousness": 60, "extraversion": 60, "agreeableness": 60, "neuroticism": 40, "honesty_humility": 60, "mbti": "INTJ", "epistemic_stance": "empirical_skeptic"},
  {"name": "Ada Vane", "openness": 62, "conscientiousness": 60, "extraversion": 58, "agreeableness": 60, "neuroticism": 40, "honesty_humility": 60, "mbti": "INTJ", "epistemic_stance": "empirical_skeptic"},
  {"name": "Ada Vane", "openness": 60, "conscientiousness": 61, "extraversion": 60, "agreeableness": 59, "neuroticism": 41, "honesty_humility": 60, "mbti": "INTJ", "epistemic_stance": "empirical_skeptic"}]}"#;

#[test]
fn a_panel_is_kept_diverse_and_unique() {
    let request = PanelRequest { topic: "the ethics of lighthouses".into(), size: 3, inspiration: Vec::new() };
    assert!(panel_prompt(&request).contains("panel of 3 different members"));
    let panel = panel_from_reply(CLONES, &request, &ctx(&[])).expect("parses");
    assert_eq!(panel.len(), 3);
    assert!(diversity(&panel).is_empty(), "too-close members are pushed apart");
    let handles: std::collections::BTreeSet<_> = panel.iter().map(|m| m.profile().handle.clone()).collect();
    assert_eq!(handles.len(), 3, "every member gets its own handle");
    for member in &panel {
        assert!(budget_remaining(&member.profile().config) >= 0);
    }
}

#[test]
fn the_diversity_check_flags_clones() {
    let spec = keeper();
    assert_eq!(diversity(&[spec.clone(), spec.clone(), spec]), vec![(0, 1), (0, 2), (1, 2)]);
}

#[test]
fn the_fallback_is_coherent_valid_and_stable() {
    let request = SpecRequest::new("a patient mentor of young potters");
    let first = fallback_spec(&request, None, &ctx(&[]));
    let again = fallback_spec(&request, None, &ctx(&[]));
    assert_eq!(first.profile().name, again.profile().name, "the same words roll the same agent");
    assert_eq!(first.profile().config.archetype_class, Some(ArchetypeClass::CompassionateMentor), "the prompt says mentor");
    assert_eq!(first.profile().config.description, "a patient mentor of young potters");
    assert!(validate(&first.draft, &[]).is_empty());
    assert!(!first.essence.is_empty() && !first.sample_post.is_empty());
    let rival = fallback_spec(&request, Some(ExampleChip::Rival), &ctx(&[]));
    assert_eq!(rival.profile().config.archetype_class, Some(ArchetypeClass::ContrarianTrickster), "the chip wins");
}

#[test]
fn the_fallback_panel_mixes_classes() {
    let request = PanelRequest { topic: "tides".into(), size: 4, inspiration: Vec::new() };
    let panel = fallback_panel(&request, &ctx(&[]));
    assert_eq!(panel.len(), 4);
    let classes: std::collections::BTreeSet<_> = panel.iter().map(|m| format!("{:?}", m.profile().config.archetype_class)).collect();
    assert_eq!(classes.len(), 4);
    assert!(panel.iter().all(|m| validate(&m.draft, &[]).is_empty()));
}
