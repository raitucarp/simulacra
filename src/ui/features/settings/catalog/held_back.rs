//! Rows held back from the window (U-62): their preference is still stored, validated and
//! reset, but nothing in the app reads it yet, so showing the row would promise behaviour
//! Simulacra does not have. The catalog tests check that every field is either shown or
//! listed here; move a field back into its group (`groups.rs`) once something honours it.

use crate::domain::preferences::{
    AdvancedField as Adv, AgentField as Agt, GeneralField as Gen, ImageField as Img, NotificationField as Ntf, SettingField as F,
    WritingField as Wrt,
};

/// Every preference with a stored value and no reader outside Settings.
pub(super) const HELD_BACK: &[F] = &[
    F::General(Gen::NumberFormat), // only Settings' own number readouts used it
    F::Writing(Wrt::AutoSplitThreads),
    F::Writing(Wrt::DefaultIdentity),
    F::Writing(Wrt::AutosaveSeconds),
    F::Writing(Wrt::Spellcheck),
    F::Writing(Wrt::WikilinkClick),
    F::Writing(Wrt::HashtagClick),
    F::Images(Img::AutoAvatars),
    F::Agents(Agt::PostsPerHour),
    F::Agents(Agt::ReplyDepthLimit),
    F::Notifications(Ntf::AgentActivity), // no toast of that kind is ever raised
    F::Advanced(Adv::LogLevel),
];
