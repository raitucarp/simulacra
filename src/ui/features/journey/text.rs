//! Localized wording of the Journey: classes and titles, badges and trophies, quests,
//! objectives and Pomodoro stages.

use crate::domain::journey::pomodoro::{PomodoroLink, Stage};
use crate::domain::journey::quests::{LineId, Objective, QuestNode};
use crate::domain::journey::{title_rank, Attribute, Award, Badge, JourneyClass, Trophy};
use crate::domain::preferences::Choice;
use rust_i18n::t;

/// A translated key.
pub fn tr(key: &str) -> String {
    t!(key).to_string()
}

pub fn class_name(class: JourneyClass) -> String {
    tr(&format!("prefs.option.journey_class.{}", class.key()))
}

/// What the class is like, in a line.
pub fn class_about(class: JourneyClass) -> String {
    tr(&format!("journey.class.{}.about", class.key()))
}

/// The title of `class` at `level`.
pub fn class_title(class: JourneyClass, level: u32) -> String {
    tr(&format!("journey.class.{}.title_{}", class.key(), title_rank(level)))
}

pub fn attribute_name(attribute: Attribute) -> String {
    tr(&format!("journey.attribute.{}", attribute.key()))
}

pub fn badge_name(badge: Badge) -> String {
    let family = tr(&format!("journey.family.{}", badge.family.key()));
    t!("journey.badge_name", family = family, tier = tr(&format!("journey.tier.{}", badge.tier.key()))).to_string()
}

/// How a badge is earned.
pub fn badge_hint(badge: Badge) -> String {
    let key = format!("journey.family.{}_hint", badge.family.key());
    t!(key.as_str(), count = badge.goal).to_string()
}

pub fn trophy_name(trophy: Trophy) -> String {
    tr(&format!("journey.trophy.{}", trophy.key()))
}

/// How a trophy is earned.
pub fn trophy_hint(trophy: Trophy) -> String {
    let key = format!("journey.trophy.{}_hint", trophy.key());
    t!(key.as_str(), count = trophy.goal()).to_string()
}

pub fn award_name(award: Award) -> String {
    match award {
        Award::Badge(badge) => badge_name(badge),
        Award::Trophy(trophy) => trophy_name(trophy),
    }
}

/// The name of a line: the story's own, or the class it belongs to.
pub fn line_name(line: LineId) -> String {
    match line {
        LineId::Atlas => tr("journey.line.atlas"),
        class => tr(&format!("prefs.option.journey_class.{}", class.key())),
    }
}

pub fn quest_title(node: &QuestNode) -> String {
    tr(&format!("journey.quest.{}.title", node.id))
}

pub fn quest_story(node: &QuestNode) -> String {
    tr(&format!("journey.quest.{}.story", node.id))
}

pub fn choice_label(key: &str) -> String {
    tr(&format!("journey.choice.{key}"))
}

/// What an objective asks for.
pub fn objective_label(objective: &Objective) -> String {
    tr(&format!("journey.metric.{}", objective.metric.key()))
}

/// "2 / 5".
pub fn progress_text(done: u32, goal: u32) -> String {
    t!("journey.progress", done = done, goal = goal).to_string()
}

pub fn reward_text(xp: u32) -> String {
    t!("journey.reward", xp = xp).to_string()
}

pub fn stage_name(stage: Stage) -> String {
    tr(&format!("journey.pomodoro.stage.{}", stage.key()))
}

/// What a Pomodoro worked on, as far as its record says.
pub fn link_label(link: &PomodoroLink) -> Option<String> {
    match link {
        PomodoroLink::Post { .. } => None,
        PomodoroLink::Task { text, .. } => Some(text.clone()),
        PomodoroLink::Goal { title, .. } => Some(title.clone()),
    }
}
