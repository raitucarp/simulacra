//! The "No replies yet" card under a post nobody has answered (P18, U-47; it was "EPISTEMIC
//! GROUNDING" and only told the user to wait). It says why no agent has answered, read from the
//! same status as the title bar's AI chip (P13), and offers what fits: "Connect a model",
//! "Create an agent", "Ask an agent to reply", "Turn on autonomous posting" or the settings
//! that hold agents back. Replying yourself stays the quick reply bar's job, just below.

use super::inspector::InspectorContext;
use super::inspector_outline::{InspectorCallback, InspectorCommand};
use crate::agent::schedule::AgentsStatus;
use crate::domain::Post;
use crate::ui::components::{ArtAction, DevId};
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::Icon;
use gpui_kit::{div, FontWeight, IntoElement, ParentElement, Styled};
use rust_i18n::t;

/// Why nobody has answered, and so what the card offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Grounding {
    /// A sealed post: agents never answer it.
    Locked,
    NoModel,
    /// No agent other than the author may read the post.
    NoAgent,
    Failing,
    AskOnly,
    Quiet,
    Live,
}

impl Grounding {
    /// The reason, the fittest first: a sealed post, no model, nobody to ask, then the status.
    pub(crate) fn of(locked: bool, status: Option<AgentsStatus>, has_agent: bool) -> Self {
        match (locked, status, has_agent) {
            (true, _, _) => Self::Locked,
            (_, Some(AgentsStatus::NoModel), _) => Self::NoModel,
            (_, _, false) => Self::NoAgent,
            (_, Some(AgentsStatus::Failing), _) => Self::Failing,
            (_, Some(AgentsStatus::AskOnly), _) => Self::AskOnly,
            (_, Some(AgentsStatus::Quiet), _) => Self::Quiet,
            (_, Some(AgentsStatus::Live) | None, _) => Self::Live,
        }
    }

    /// Locale key of the card's sentence.
    pub(crate) fn text_key(self) -> &'static str {
        match self {
            Self::Locked => "empty.grounding.locked",
            Self::NoModel => "empty.grounding.no_model",
            Self::NoAgent => "empty.grounding.no_agent",
            Self::Failing => "empty.grounding.failing",
            Self::AskOnly => "empty.grounding.ask_only",
            Self::Quiet => "empty.grounding.quiet",
            Self::Live => "empty.grounding.live",
        }
    }

    /// The card's buttons, the primary first.
    pub(crate) fn actions(self, post: &Post, on: &InspectorCallback) -> Vec<ArtAction> {
        let send = |id, icon, key: &str, command: InspectorCommand| {
            let on = on.clone();
            ArtAction::new(id, icon, t!(key), move |window, cx| on(command.clone(), window, cx))
        };
        let ask = || send(dev_ids::GROUNDING_ASK, LucideIcon::Sparkles, "empty.grounding.ask", InspectorCommand::AskReply(post.id.clone()));
        match self {
            Self::Locked => Vec::new(),
            Self::NoModel => vec![send(dev_ids::GROUNDING_CONNECT, LucideIcon::KeyRound, "empty.connect_model", InspectorCommand::OpenAiSettings)],
            Self::NoAgent => vec![ArtAction::command(dev_ids::GROUNDING_AGENT, LucideIcon::UserPlus, t!("empty.create_agent"), CommandId::NewAgent)],
            Self::Failing => vec![send(dev_ids::GROUNDING_SETTINGS, LucideIcon::Settings, "agents_status.open_ai_settings", InspectorCommand::OpenAiSettings), ask()],
            Self::AskOnly => vec![ask(), send(dev_ids::GROUNDING_AUTONOMY, LucideIcon::Play, "empty.grounding.autonomy", InspectorCommand::EnableAutonomy)],
            Self::Quiet => vec![ask(), send(dev_ids::GROUNDING_SETTINGS, LucideIcon::Moon, "agents_status.change_quiet", InspectorCommand::OpenAgentSettings)],
            Self::Live => vec![ask()],
        }
    }
}

/// The card under `post`, which has no replies yet.
pub(crate) fn render_grounding_callout(ctx: &InspectorContext<'_>, post: &Post) -> impl IntoElement {
    let theme = ctx.theme;
    let has_agent = ctx.state.room_for(post).iter().any(|agent| agent.id != post.author_id);
    let grounding = Grounding::of(post.is_locked(), ctx.view.agents, has_agent);
    let buttons = grounding.actions(post, &ctx.on_inspector).into_iter().enumerate().map(|(at, action)| if at == 0 { action.button().primary() } else { action.button().outline() });
    let title = div()
        .font_family(theme.font_family_display.clone())
        .text_size(theme.font_size_sm)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_primary)
        .child(t!("feed.grounding_context_title").to_string());
    let heading = div().flex().items_center().gap(theme.spacing_xs).child(Icon::new(LucideIcon::MessageSquareReply).size(theme.font_size_sm).text_color(theme.accent_brand_text)).child(title);
    let text = div().font_family(theme.font_family_body.clone()).text_size(theme.font_size_xs).text_color(theme.text_secondary).child(t!(grounding.text_key()).to_string());
    div()
        .dev_id(dev_ids::GROUNDING_CARD)
        .m(theme.panel_padding)
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(heading)
        .child(text)
        .child(div().flex().flex_wrap().gap(theme.control_gap).children(buttons))
}

#[cfg(test)]
mod tests {
    use super::Grounding;
    use crate::agent::schedule::AgentsStatus;

    #[test]
    fn the_card_names_the_first_thing_holding_agents_back() {
        assert_eq!(Grounding::of(true, Some(AgentsStatus::Live), true), Grounding::Locked);
        assert_eq!(Grounding::of(false, Some(AgentsStatus::NoModel), false), Grounding::NoModel, "a model before an agent");
        assert_eq!(Grounding::of(false, Some(AgentsStatus::AskOnly), false), Grounding::NoAgent);
        assert_eq!(Grounding::of(false, Some(AgentsStatus::AskOnly), true), Grounding::AskOnly);
        assert_eq!(Grounding::of(false, Some(AgentsStatus::Quiet), true), Grounding::Quiet);
        assert_eq!(Grounding::of(false, None, true), Grounding::Live);
    }
}
