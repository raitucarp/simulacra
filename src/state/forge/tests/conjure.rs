//! Agent from a description: prompt → spec through a stubbed generator, range repair and
//! the gate. Tweaks, panels and the offline fallback are in `conjure_more`.

use super::*;
use crate::domain::portrait::AvatarMode;
use crate::domain::preferences::AgentPrefs;
use crate::state::forge::conjure::*;

/// A well-formed reply for the lighthouse keeper, as a model would send it.
pub(super) const KEEPER: &str = r#"Here you go:
```json
{"name": "Halvard Brine", "occupation": "Retired lighthouse keeper", "age": 71, "bio": "Kept the Skerry light for forty years.",
 "primary_language": "English", "openness": 55, "conscientiousness": 80, "extraversion": 20, "agreeableness": 30, "neuroticism": 45,
 "honesty_humility": 70, "mbti": "ISTJ", "punctuation_habit": "minimal", "active_hours_start": 5, "active_hours_end": 14,
 "is_active": true, "assembly_strategy": "full_human_synthesis", "system_prompt": "You never use exclamation marks.",
 "essence": "A grumpy keeper of lights and Stoic maxims.", "voice_sample": "Calm seas teach nothing.",
 "sample_post": "Epictetus had it right. The fog does not care.", "beliefs": [{"proposition": "Virtue is enough", "credence": 85}, "Noise is a vice"],
 "image": {"style": "ink", "mood": "melancholic", "palette": "cool", "framing": "head_shoulders", "avoid": ["text"]}, "avatar": "emblem"}
```"#;

pub(super) fn ctx(existing: &[Profile]) -> SpecContext<'_> {
    SpecContext { kind: ForgeKind::Agent, network_id: NET.into(), existing, seed: 7 }
}

/// The stubbed generator: checks the prompt it is given and answers with `reply`.
fn stub(reply: &'static str) -> impl Fn(&str, &str) -> String {
    move |system, user| {
        assert_eq!(system, SYSTEM_PROMPT);
        assert!(user.contains("lighthouse keeper") && user.contains("EVERY key"), "{user}");
        reply.to_string()
    }
}

pub(super) fn generate(generator: impl Fn(&str, &str) -> String, request: &SpecRequest, existing: &[Profile]) -> AgentSpec {
    let reply = generator(SYSTEM_PROMPT, &spec_prompt(request));
    spec_from_reply(&reply, &ctx(existing)).expect("a sheet")
}

pub(super) fn keeper() -> AgentSpec {
    let request = SpecRequest::new("a grumpy retired lighthouse keeper who reads Stoics and hates exclamation marks");
    generate(stub(KEEPER), &request, &[])
}

#[test]
fn the_prompt_asks_for_every_field_and_the_preview_keys() {
    let request = SpecRequest { surprise: 90, detail: 10, inspiration: vec!["Noise is good.".into()], ..SpecRequest::new("a lighthouse keeper") };
    let prompt = spec_prompt(&request);
    for key in ["name", "system_prompt", "active_hours_end", "is_active", "assembly_strategy", "active_days", "essence", "sample_post", "beliefs", "image"] {
        assert!(prompt.contains(key), "{key}");
    }
    assert!(prompt.contains("Be surprising") && prompt.contains("Keep every text short"));
    assert!(prompt.contains("> Noise is good.") && prompt.contains("disagree"));
}

#[test]
fn a_reply_maps_onto_a_complete_valid_spec() {
    let spec = keeper();
    let cfg = &spec.profile().config;
    assert_eq!((spec.profile().name.as_str(), cfg.age, cfg.mbti), ("Halvard Brine", 71, crate::domain::MbtiType::Istj));
    assert_eq!(cfg.system_prompt, "You never use exclamation marks.");
    assert!(spec.profile().handle.starts_with("@halvard"), "{}", spec.profile().handle);
    assert!(matches!(cfg.avatar, Some(AvatarMode::Emblem(_))));
    assert_eq!(spec.essence, "A grumpy keeper of lights and Stoic maxims.");
    assert_eq!(spec.beliefs, vec![SeedBelief { proposition: "Virtue is enough".into(), credence: 85 }, SeedBelief { proposition: "Noise is a vice".into(), credence: 70 }]);
    assert_eq!(spec.image.style, crate::domain::image_prompt::ImageStyle::Ink);
    assert_eq!(spec.trait_bars()[0], (ScoreField::Openness, 55));
    assert!(validate(&spec.draft, &[]).is_empty(), "{:?}", validate(&spec.draft, &[]));
}

#[test]
fn out_of_range_and_invalid_values_are_repaired_not_reported() {
    let reply = r#"{"name": "zz", "openness": 300, "conscientiousness": 100, "extraversion": 100, "agreeableness": 100, "neuroticism": 100,
        "honesty_humility": 100, "age": 900, "primary_language": "", "is_active": "yes", "active_hours_start": 9, "active_hours_end": 9,
        "assembly_strategy": "custom_template", "prompt_template": "{{nope}}", "active_days": [], "bio": ""}"#;
    let taken = [existing("agent_x", "Socrates", "@socrates")];
    let spec = spec_from_reply(reply, &ctx(&taken)).expect("parses");
    let cfg = &spec.profile().config;
    assert!(validate(&spec.draft, &taken).is_empty(), "{:?}", validate(&spec.draft, &taken));
    assert!(budget_remaining(cfg) >= 0, "the personality build fits its budget");
    assert!(cfg.age <= 110 && cfg.active_hours_start != cfg.active_hours_end);
    assert_eq!(cfg.assembly_strategy, crate::domain::PromptAssemblyStrategy::default());
    assert_ne!(spec.profile().name, "zz");
}

#[test]
fn a_taken_name_gets_a_free_handle() {
    let taken = [existing("agent_h", "Halvard Brine", "@halvardbrine")];
    let spec = generate(stub(KEEPER), &SpecRequest::new("a lighthouse keeper"), &taken);
    assert_ne!(spec.profile().handle, "@halvardbrine");
    assert!(validate(&spec.draft, &taken).is_empty());
}

#[test]
fn the_gate_wants_a_key_and_respects_quiet_hours() {
    let quiet = AgentPrefs { quiet_hours: true, quiet_start: 22, quiet_end: 7, ..AgentPrefs::default() };
    assert_eq!(gate(false, &quiet, 12, false), Gate::NoKey);
    assert_eq!(gate(true, &quiet, 23, false), Gate::Quiet);
    assert_eq!(gate(true, &quiet, 23, true), Gate::Ready, "generate anyway");
    assert_eq!(gate(true, &quiet, 12, false), Gate::Ready);
}
