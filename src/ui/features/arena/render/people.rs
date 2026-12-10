//! How the Arena names a debater (U-61): avatar and name as one profile reference, with the
//! profile's hover card and a click (or Enter) that opens it, as everywhere else in the app. A
//! speaker no longer in the network keeps a plain name.

use super::super::panel::ArenaPanel;
use crate::domain::ProfileId;
use crate::ui::components::profile_ref;
use gpui_kit::*;

impl ArenaPanel {
    /// `agent` as avatar plus name, the name styled by `style` and cut to one line (the hover
    /// card shows it whole); `scope` tells the places one agent appears apart.
    pub(super) fn person(&self, scope: impl std::fmt::Display, agent: &ProfileId, style: Div) -> AnyElement {
        let theme = &self.theme;
        match self.data.agent(agent) {
            Some(choice) => profile_ref(scope, &choice.profile, theme.avatar_size_sm, style.truncate().child(choice.name.clone()), theme),
            None => style.child(self.data.agent_name(agent)).into_any_element(),
        }
    }

    /// The speaker style of transcripts and verdicts: small, semibold, primary.
    pub(super) fn speaker_style(&self) -> Div {
        let theme = &self.theme;
        div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary)
    }
}
