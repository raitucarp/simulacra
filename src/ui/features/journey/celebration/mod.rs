//! Celebrations: a card with the art of a new level, an award or a finished quest, and a
//! short burst of particles behind it (none with reduced motion). One at a time; each leaves
//! by itself, or on a click. Nothing here blocks the rest of the window.

mod kind;
mod particles;

pub use kind::Celebration;
pub use particles::{burst, Particle, PARTICLES};

use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::illustration::Illustration;
use gpui_kit::*;
use particles::burst_canvas;
use std::collections::VecDeque;
use std::time::Duration;

/// How long a card stays.
const STAY: Duration = Duration::from_secs(6);
const BURST_ID: &str = "journey-celebration-burst";
/// Cards kept waiting at most (the newest awards matter most).
const MAX_WAITING: usize = 4;

/// The layer over the window that shows them.
pub struct CelebrationLayer {
    waiting: VecDeque<Celebration>,
    /// Bumped per card, so each burst plays once.
    shown: u64,
    theme: ThemeTokens,
    timer: Option<Task<()>>,
}

impl CelebrationLayer {
    pub fn new(theme: ThemeTokens) -> Self {
        Self { waiting: VecDeque::new(), shown: 0, theme, timer: None }
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens) {
        if &self.theme != theme {
            self.theme = theme.clone();
        }
    }

    pub fn is_showing(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Shows `celebrations` after those already waiting.
    pub fn push(&mut self, celebrations: impl IntoIterator<Item = Celebration>, cx: &mut Context<Self>) {
        let idle = self.waiting.is_empty();
        self.waiting.extend(celebrations);
        self.waiting.truncate(MAX_WAITING);
        if idle && !self.waiting.is_empty() {
            self.present(cx);
        }
    }

    /// Starts the stay of the card in front.
    fn present(&mut self, cx: &mut Context<Self>) {
        self.shown += 1;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(STAY).await;
            let _ = this.update(cx, |layer, cx| layer.next(cx));
        }));
        cx.notify();
    }

    /// Puts the card away and shows the next one.
    pub fn next(&mut self, cx: &mut Context<Self>) {
        self.waiting.pop_front();
        self.timer = None;
        if self.waiting.is_empty() {
            cx.notify();
        } else {
            self.present(cx);
        }
    }

    fn card(&self, celebration: Celebration, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let (heading, line) = celebration.words();
        let card = div()
            .id(dev_ids::JOURNEY_CELEBRATION)
            .occlude()
            .w(theme.journey_celebration_width)
            .flex()
            .flex_col()
            .items_center()
            .gap(theme.spacing_xs)
            .p(theme.card_padding)
            .rounded(theme.radius_lg)
            .bg(theme.bg_elevated)
            .border(theme.border_width_hairline)
            .border_color(theme.accent_brand_border)
            .shadow(vec![BoxShadow::new(Pixels::ZERO, theme.shadow_offset_y, theme.shadow.into()).blur_radius(theme.shadow_blur)])
            .cursor_pointer()
            .on_click(cx.listener(|layer, _, _, cx| layer.next(cx)))
            .child(Illustration::journey(celebration.art()).width(theme.journey_celebration_art))
            .child(div().text_size(theme.font_size_lg).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(heading))
            .child(div().text_size(theme.font_size_sm).text_center().text_color(theme.text_secondary).child(line));
        observed(card).into_any_element()
    }
}

impl Render for CelebrationLayer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(celebration) = self.waiting.front().copied() else { return div().into_any_element() };
        let theme = self.theme.clone();
        let particles = (!cx.reduce_motion()).then(|| {
            let motion = Animation::new(Duration::from_millis(theme.journey_celebration_ms as u64));
            let (seed, colours) = (self.shown, theme.clone());
            let field = div().absolute().top_0().left_0().w_full().h(theme.journey_confetti_height);
            field.with_animation(ElementId::NamedInteger(BURST_ID.into(), seed), motion, move |field, delta| field.child(burst_canvas(seed, delta, colours.clone())))
        });
        let card = div().w_full().pt(theme.journey_celebration_top).flex().justify_center().child(self.card(celebration, cx));
        div().absolute().top_0().left_0().w_full().children(particles).child(card).into_any_element()
    }
}
