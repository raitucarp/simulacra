//! Fields of the Journey category (WS4).

use super::macros::category_fields;
use super::value::{choice, choice_value, choices, count, number, number_value, toggle, FieldKind, NumberUnit, SettingValue};
use crate::domain::preferences::{CadenceView, JourneyClass, JourneyPrefs};
use crate::domain::preferences::{DAILY_QUESTS, LONG_BREAK_MINUTES, POMODORO_ROUNDS, SHORT_BREAK_MINUTES, WORK_MINUTES};

category_fields! {
    /// A Journey preference.
    JourneyField {
        Enabled => "enabled", XpToasts => "xp_toasts", Celebrations => "celebrations", Class => "class", DailyQuests => "daily_quests",
        CadenceView => "cadence_view", CountReviews => "count_reviews", CountFocus => "count_focus", WorkMinutes => "work_minutes",
        ShortBreak => "short_break_minutes", LongBreak => "long_break_minutes", Rounds => "rounds", AutoStart => "auto_start",
        Sound => "sound", PeriodNotices => "period_notices",
    }
}

impl JourneyField {
    pub fn kind(self) -> FieldKind {
        match self {
            Self::Enabled | Self::XpToasts | Self::Celebrations | Self::CountReviews | Self::CountFocus => FieldKind::Toggle,
            Self::AutoStart | Self::Sound | Self::PeriodNotices => FieldKind::Toggle,
            Self::Class => choices::<JourneyClass>(),
            Self::CadenceView => choices::<CadenceView>(),
            Self::DailyQuests => number(DAILY_QUESTS, NumberUnit::QuestsPerDay),
            Self::WorkMinutes => number(WORK_MINUTES, NumberUnit::Minutes),
            Self::ShortBreak => number(SHORT_BREAK_MINUTES, NumberUnit::Minutes),
            Self::LongBreak => number(LONG_BREAK_MINUTES, NumberUnit::Minutes),
            Self::Rounds => number(POMODORO_ROUNDS, NumberUnit::Rounds),
        }
    }

    pub fn get(self, prefs: &JourneyPrefs) -> SettingValue {
        match self {
            Self::Enabled => SettingValue::Toggle(prefs.enabled),
            Self::XpToasts => SettingValue::Toggle(prefs.xp_toasts),
            Self::Celebrations => SettingValue::Toggle(prefs.celebrations),
            Self::Class => choice_value(prefs.class),
            Self::DailyQuests => number_value(prefs.daily_quests),
            Self::CadenceView => choice_value(prefs.cadence_view),
            Self::CountReviews => SettingValue::Toggle(prefs.count_reviews),
            Self::CountFocus => SettingValue::Toggle(prefs.count_focus),
            Self::WorkMinutes => number_value(prefs.work_minutes),
            Self::ShortBreak => number_value(prefs.short_break_minutes),
            Self::LongBreak => number_value(prefs.long_break_minutes),
            Self::Rounds => number_value(prefs.rounds),
            Self::AutoStart => SettingValue::Toggle(prefs.auto_start),
            Self::Sound => SettingValue::Toggle(prefs.sound),
            Self::PeriodNotices => SettingValue::Toggle(prefs.period_notices),
        }
    }

    pub fn set(self, prefs: JourneyPrefs, value: &SettingValue) -> JourneyPrefs {
        match self {
            Self::Enabled => JourneyPrefs { enabled: toggle(value, prefs.enabled), ..prefs },
            Self::XpToasts => JourneyPrefs { xp_toasts: toggle(value, prefs.xp_toasts), ..prefs },
            Self::Celebrations => JourneyPrefs { celebrations: toggle(value, prefs.celebrations), ..prefs },
            Self::Class => JourneyPrefs { class: choice(value, prefs.class), ..prefs },
            Self::DailyQuests => JourneyPrefs { daily_quests: count(value, prefs.daily_quests), ..prefs },
            Self::CadenceView => JourneyPrefs { cadence_view: choice(value, prefs.cadence_view), ..prefs },
            Self::CountReviews => JourneyPrefs { count_reviews: toggle(value, prefs.count_reviews), ..prefs },
            Self::CountFocus => JourneyPrefs { count_focus: toggle(value, prefs.count_focus), ..prefs },
            Self::WorkMinutes => JourneyPrefs { work_minutes: count(value, prefs.work_minutes), ..prefs },
            Self::ShortBreak => JourneyPrefs { short_break_minutes: count(value, prefs.short_break_minutes), ..prefs },
            Self::LongBreak => JourneyPrefs { long_break_minutes: count(value, prefs.long_break_minutes), ..prefs },
            Self::Rounds => JourneyPrefs { rounds: count(value, prefs.rounds), ..prefs },
            Self::AutoStart => JourneyPrefs { auto_start: toggle(value, prefs.auto_start), ..prefs },
            Self::Sound => JourneyPrefs { sound: toggle(value, prefs.sound), ..prefs },
            Self::PeriodNotices => JourneyPrefs { period_notices: toggle(value, prefs.period_notices), ..prefs },
        }
    }
}
