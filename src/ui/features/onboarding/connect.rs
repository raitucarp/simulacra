//! The tour's "Connect a model" step (U-21): which model agents write with (or that none is
//! set yet), "Choose a model and key" (Settings › AI & Models, the tour waits behind it),
//! "Test connection" with its answer, the autonomous-posting switch, and what goes to the
//! provider when an agent writes (U-18: said where it happens, not only in Settings).

use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Where the last "Test connection" stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ConnectTest {
    #[default]
    Idle,
    /// Its request is out.
    Testing,
    Passed,
    /// The plain reason it failed.
    Failed(String),
}

/// What the step shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectView {
    /// "OpenAI · gpt-4o-mini" once a key is set (`None`: no model yet).
    pub model: Option<String>,
    /// The provider requests go to, named in the privacy line.
    pub provider: String,
    pub test: ConnectTest,
    /// Settings › Agents › Autonomous posting.
    pub autonomy: bool,
}

/// What the step asks its owner to do.
#[derive(Clone)]
pub struct ConnectActions {
    pub setup: Rc<dyn Fn(&mut Window, &mut App)>,
    pub test: Rc<dyn Fn(&mut Window, &mut App)>,
    pub autonomy: Rc<dyn Fn(bool, &mut Window, &mut App)>,
}

fn line(theme: &ThemeTokens, icon: LucideIcon, color: Hsla, text: String) -> Div {
    let icon = div().flex_none().text_color(color).child(Icon::new(icon).size(theme.icon_size_sm));
    div().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_sm).child(icon).child(div().min_w_0().text_color(theme.text_primary).child(text))
}

/// The model line and "Choose a model and key".
fn model_row(view: &ConnectView, actions: &ConnectActions, theme: &ThemeTokens) -> Div {
    let text = match &view.model {
        Some(model) => line(theme, LucideIcon::CircleCheck, theme.accent_success_text.into(), t!("connect.model_set", model = model).to_string()),
        None => line(theme, LucideIcon::KeyRound, theme.warning_text.into(), t!("connect.no_model").to_string()),
    };
    let setup = actions.setup.clone();
    let button = Button::new(dev_ids::ONBOARDING_CONNECT_SETUP).outline().small().icon(LucideIcon::Settings).label(t!("connect.setup").to_string()).on_click(move |_, w, cx| setup(w, cx));
    div().flex().flex_wrap().items_center().justify_between().gap(theme.control_gap).child(text).child(button)
}

/// "Test connection" and what came back.
fn test_row(view: &ConnectView, actions: &ConnectActions, theme: &ThemeTokens) -> Div {
    let answer = match &view.test {
        ConnectTest::Idle => None,
        ConnectTest::Testing => Some(line(theme, LucideIcon::Activity, theme.text_secondary.into(), t!("connect.testing").to_string())),
        ConnectTest::Passed => Some(line(theme, LucideIcon::CircleCheck, theme.accent_success_text.into(), t!("connect.passed").to_string())),
        ConnectTest::Failed(reason) => Some(line(theme, LucideIcon::CircleAlert, theme.accent_danger_text.into(), reason.clone())),
    };
    let test = actions.test.clone();
    let button = Button::new(dev_ids::ONBOARDING_CONNECT_TEST)
        .outline()
        .small()
        .icon(LucideIcon::Zap)
        .label(t!("connect.test").to_string())
        .disabled(view.model.is_none() || view.test == ConnectTest::Testing)
        .on_click(move |_, w, cx| test(w, cx));
    div().flex().flex_wrap().items_center().gap(theme.control_gap).child(button).children(answer)
}

/// The autonomous-posting switch and what it means.
fn autonomy_row(view: &ConnectView, actions: &ConnectActions, theme: &ThemeTokens) -> Div {
    let toggle = actions.autonomy.clone();
    let switch = Switch::new(dev_ids::ONBOARDING_CONNECT_AUTONOMY).checked(view.autonomy).small().label(t!("connect.autonomy").to_string()).on_click(move |on, w, cx| toggle(*on, w, cx));
    let hint = if view.autonomy { "connect.autonomy_on" } else { "connect.autonomy_off" };
    div().flex().flex_col().gap(theme.spacing_2xs).child(switch).child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(t!(hint).to_string()))
}

/// The whole step body, under its title and line.
pub(super) fn connect_panel(view: &ConnectView, actions: &ConnectActions, theme: &ThemeTokens) -> Div {
    let privacy = t!("connect.privacy", provider = view.provider).to_string();
    div()
        .w_full()
        .max_w(theme.reader_measure_narrow_width)
        .p(theme.card_padding)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .text_left()
        .rounded(theme.radius_lg)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(model_row(view, actions, theme))
        .child(test_row(view, actions, theme))
        .child(autonomy_row(view, actions, theme))
        .child(line(theme, LucideIcon::Lock, theme.text_secondary.into(), privacy).text_size(theme.font_size_xs))
}
