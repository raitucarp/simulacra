//! The title bar's agent chips (P13, U-21, U-22). The status chip says whether agents can
//! speak and, in its menu, why not and what to do about it. While agents write, a second chip
//! says how many ("2 agents writing…"), names them, and offers Pause.

use crate::agent::schedule::AgentsStatus;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuHandler, MenuItem, MenuSection, MenuSpec, MenuText};
use crate::i18n::{plural_key, t_count};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, Anchor, Div, IntoElement, ParentElement, Styled};
use rust_i18n::t;

/// What the chips can ask the shell to do.
#[derive(Clone)]
pub struct AgentsChipActions {
    pub open_ai_settings: MenuHandler,
    pub open_agent_settings: MenuHandler,
    pub turn_on: MenuHandler,
    pub pause: MenuHandler,
    pub test: MenuHandler,
}

/// What the chips show.
pub struct AgentsChips {
    pub status: AgentsStatus,
    /// The agents writing now, by name.
    pub writing: Vec<String>,
    /// How many more wait for a turn.
    pub waiting: usize,
    pub on: AgentsChipActions,
}

fn status_icon(status: AgentsStatus) -> LucideIcon {
    match status {
        AgentsStatus::NoModel => LucideIcon::KeyRound,
        AgentsStatus::Failing => LucideIcon::CircleAlert,
        AgentsStatus::AskOnly => LucideIcon::Pause,
        AgentsStatus::Quiet => LucideIcon::Moon,
        AgentsStatus::Live => LucideIcon::Activity,
    }
}

fn item(id: &'static str, key: &'static str, icon: LucideIcon, run: &MenuHandler) -> MenuItem {
    MenuItem::new(id, MenuText::key(key)).icon(icon).handler(run.clone())
}

/// The status menu: the reason, then what can be done about it.
fn status_menu(status: AgentsStatus, on: &AgentsChipActions) -> MenuSpec {
    let reason_key = format!("agents_status.{}.reason", status.key());
    let reason = MenuItem::new("agents-status.reason", MenuText::keyed(reason_key.clone(), t!(&reason_key).to_string())).inert();
    let test = item("agents-status.test", "connect.test", LucideIcon::Zap, &on.test);
    let actions = match status {
        AgentsStatus::NoModel => vec![item("agents-status.connect", "connect.setup", LucideIcon::Settings, &on.open_ai_settings)],
        AgentsStatus::Failing => vec![test, item("agents-status.ai-settings", "agents_status.open_ai_settings", LucideIcon::Settings, &on.open_ai_settings)],
        AgentsStatus::AskOnly => vec![item("agents-status.turn-on", "connect.autonomy", LucideIcon::Play, &on.turn_on), test],
        AgentsStatus::Quiet => vec![item("agents-status.quiet", "agents_status.change_quiet", LucideIcon::Moon, &on.open_agent_settings), item("agents-status.pause", "agents_status.pause", LucideIcon::Pause, &on.pause)],
        AgentsStatus::Live => vec![item("agents-status.pause", "agents_status.pause", LucideIcon::Pause, &on.pause), test],
    };
    MenuSpec::new().section(MenuSection::new().entry(reason)).section(MenuSection::new().entries(actions))
}

/// The writing menu: who is writing, how many wait, and Pause.
fn writing_menu(chips: &AgentsChips) -> MenuSpec {
    let names = chips.writing.iter().map(|name| MenuItem::new("agents-writing.name", MenuText::plain(name.clone())).icon(LucideIcon::Pencil).inert());
    let waiting = (chips.waiting > 0).then(|| MenuItem::new("agents-writing.waiting", MenuText::keyed(plural_key("agents_writing.waiting", chips.waiting), t_count("agents_writing.waiting", chips.waiting))).inert());
    let pause = chips.status.posts_on_its_own().then(|| item("agents-writing.pause", "agents_status.pause", LucideIcon::Pause, &chips.on.pause).detail(MenuText::key("agents_writing.pause_detail")));
    let who = MenuSection::new().entries(names).entry_opt(waiting);
    MenuSpec::new().section(who).section(MenuSection::new().entry_opt(pause))
}

fn status_chip(chips: &AgentsChips) -> impl IntoElement {
    let (status, on) = (chips.status, chips.on.clone());
    let (label_key, reason_key) = (format!("agents_status.{}.label", status.key()), format!("agents_status.{}.reason", status.key()));
    let (label, reason) = (t!(&label_key).to_string(), t!(&reason_key).to_string());
    Button::new(dev_ids::TITLE_BAR_AGENTS_STATUS)
        .ghost()
        .compact()
        .icon(Icon::new(status_icon(status)))
        .label(label)
        .tooltip(reason)
        .when(status.needs_attention(), |chip| chip.outline())
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, window, cx| render_menu(menu, &status_menu(status, &on), window, cx))
}

fn writing_chip(chips: &AgentsChips) -> impl IntoElement {
    let label = t_count("agents_writing.label", chips.writing.len());
    let menu = writing_menu(chips);
    Button::new(dev_ids::TITLE_BAR_AGENTS_WRITING)
        .ghost()
        .compact()
        .icon(Icon::new(LucideIcon::Pencil))
        .label(label)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The writing chip (while agents write) and the status chip.
pub(super) fn render_agents_chips(chips: AgentsChips, theme: &ThemeTokens) -> impl IntoElement {
    let row: Div = div().flex().flex_none().items_center().gap(theme.spacing_xs).mr(theme.spacing_sm);
    row.when(!chips.writing.is_empty(), |row| row.child(writing_chip(&chips))).child(status_chip(&chips))
}
