use crate::domain::journey::class::TITLE_LEVELS;
use crate::domain::journey::pomodoro::Stage;
use crate::domain::journey::quests::{LineId, Next};
use crate::domain::journey::{Attribute, Family, JourneyClass, Metric, Tier, Trophy};
use crate::domain::preferences::Choice;
use crate::i18n::Language;
use crate::ui::features::journey::JourneyTab;

/// Every key the screen builds from a closed set.
fn keys() -> Vec<String> {
    let mut keys: Vec<String> = JourneyTab::ALL.iter().map(|tab| tab.label_key()).collect();
    keys.extend(Attribute::ALL.iter().map(|a| format!("journey.attribute.{}", a.key())));
    keys.extend(Metric::ALL.iter().map(|m| format!("journey.metric.{}", m.key())));
    keys.extend(Tier::ALL.iter().map(|t| format!("journey.tier.{}", t.key())));
    keys.extend(Family::ALL.iter().flat_map(|f| ["", "_hint"].map(|part| format!("journey.family.{}{part}", f.key()))));
    keys.extend(Trophy::ALL.iter().flat_map(|t| ["", "_hint"].map(|part| format!("journey.trophy.{}{part}", t.key()))));
    keys.extend(Stage::ALL.iter().map(|s| format!("journey.pomodoro.stage.{}", s.key())));
    for class in JourneyClass::ALL {
        keys.push(format!("journey.class.{}.about", class.key()));
        keys.push(format!("prefs.option.journey_class.{}", class.key()));
        keys.extend((0..TITLE_LEVELS.len()).map(|rank| format!("journey.class.{}.title_{rank}", class.key())));
    }
    for node in LineId::ALL.iter().flat_map(|line| line.nodes()) {
        keys.extend(["title", "story"].map(|part| format!("journey.quest.{}.{part}", node.id)));
        if let Next::Choice(roads) = node.next {
            keys.extend(roads.iter().map(|road| format!("journey.choice.{}", road.key)));
        }
    }
    keys
}

#[test]
fn every_journey_text_resolves_in_every_locale() {
    let keys = keys();
    assert!(keys.len() > 180, "only {} keys", keys.len());
    for language in Language::ALL {
        for key in &keys {
            assert!(crate::_rust_i18n_try_translate(language.code(), key).is_some(), "{}: unresolved {key}", language.code());
        }
    }
}
