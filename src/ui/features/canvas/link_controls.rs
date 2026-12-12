//! The controls of the connection inspector: the type menu (in two short labelled
//! sections), three-way switches for direction, dash, thickness and routing, and the colour
//! swatches. Each control changes the selected connection through [`CanvasPanel::restyle`].

use super::panel::CanvasPanel;
use crate::ui::components::DevId;
use crate::domain::canvas::{Connection, Dash, Direction, LinkKind, Routing, Weight};
use crate::domain::post::Tint;
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText};
use gpui_kit::*;

/// The icon of a type in menus.
pub(super) const fn kind_icon(kind: LinkKind) -> LucideIcon {
    match kind {
        LinkKind::Supports => LucideIcon::Check,
        LinkKind::Contradicts => LucideIcon::CircleX,
        LinkKind::Causes => LucideIcon::Zap,
        LinkKind::LeadsTo => LucideIcon::ArrowRight,
        LinkKind::ExampleOf => LucideIcon::Lightbulb,
        LinkKind::PartOf => LucideIcon::Layers,
        LinkKind::QuestionFor => LucideIcon::HelpCircle,
        LinkKind::Answers => LucideIcon::MessageSquareReply,
        LinkKind::Custom => LucideIcon::Tag,
    }
}

const ARGUMENT: [LinkKind; 4] = [LinkKind::Supports, LinkKind::Contradicts, LinkKind::QuestionFor, LinkKind::Answers];
const STRUCTURE: [LinkKind; 5] = [LinkKind::Causes, LinkKind::LeadsTo, LinkKind::ExampleOf, LinkKind::PartOf, LinkKind::Custom];

/// One three-way switch: its id prefix, then each option's key, icon and value.
pub(super) type Choice<T> = (&'static str, [(&'static str, LucideIcon, T); 3]);

pub(super) const DIRECTIONS: Choice<Direction> = ("direction", [("none", LucideIcon::Minus, Direction::None), ("forward", LucideIcon::ArrowRight, Direction::Forward), ("both", LucideIcon::ArrowLeftRight, Direction::Both)]);
pub(super) const DASHES: Choice<Dash> = ("dash", [("solid", LucideIcon::Minus, Dash::Solid), ("dashed", LucideIcon::MoreHorizontal, Dash::Dashed), ("dotted", LucideIcon::Ellipsis, Dash::Dotted)]);
pub(super) const WEIGHTS: Choice<Weight> = ("weight", [("thin", LucideIcon::Feather, Weight::Thin), ("regular", LucideIcon::Minus, Weight::Regular), ("bold", LucideIcon::Bold, Weight::Bold)]);
pub(super) const ROUTES: Choice<Routing> = ("routing", [("curved", LucideIcon::Waypoints, Routing::Curved), ("straight", LucideIcon::Minus, Routing::Straight), ("elbow", LucideIcon::CornerDownLeft, Routing::Elbow)]);

/// `link` as `kind`; a custom one keeps its words or takes the stock name.
fn retype(link: &mut Connection, kind: LinkKind) {
    *link = link.clone().retyped(kind);
    if kind == LinkKind::Custom && link.label.is_empty() {
        link.label = rust_i18n::t!("canvas.link.custom_default").to_string();
    }
}

impl CanvasPanel {
    /// The type menu of the selected connection.
    pub(super) fn type_menu(&self, cx: &mut Context<Self>) -> MenuSpec {
        let panel = cx.entity().downgrade();
        let item = |kind: LinkKind| {
            let panel = panel.clone();
            let key = format!("canvas.link.kind.{}", kind.key());
            MenuItem::new(key.clone(), MenuText::key(key)).icon(kind_icon(kind)).on_click(move |_, cx| {
                let _ = panel.update(cx, |this, cx| this.restyle(cx, |link| retype(link, kind)));
            })
        };
        MenuSpec::new()
            .section(MenuSection::labelled("canvas.link.group.argument").entries(ARGUMENT.map(item)))
            .section(MenuSection::labelled("canvas.link.group.structure").entries(STRUCTURE.map(item)))
    }

    /// A three-way switch over one property of the selected connection.
    pub(super) fn switch<T: Copy + PartialEq + 'static>(&self, (prefix, options): Choice<T>, current: T, set: fn(&mut Connection, T), cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let pills = options.map(|(key, icon, value)| {
            let segment = Segment { id: dev_ids::item(dev_ids::CANVAS_INSPECTOR, &format!("{prefix}-{key}")), icon, label: tr(&format!("canvas.link.{prefix}.{key}")), active: current == value, active_icon_color: theme.accent_brand };
            let panel = cx.entity().downgrade();
            segment_pill(segment, theme, move |_, cx| {
                let _ = panel.update(cx, |this, cx| this.restyle(cx, |link| set(link, value)));
            })
        });
        segmented_track(theme).children(pills)
    }

    /// The colour swatches: none, then each tint.
    pub(super) fn swatches(&self, current: Option<Tint>, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let options = std::iter::once(None).chain(Tint::ALL.iter().copied().map(Some));
        let dots = options.map(|tint| {
            let fill = tint.map_or(theme.text_muted, |tint| crate::theme::tint_colors(tint, theme).border);
            let ring = if current == tint { theme.text_primary } else { theme.border };
            let key = tint.map_or("none", Tint::key);
            div().dev_id(dev_ids::item(dev_ids::CANVAS_INSPECTOR, &format!("tint-{key}"))).size(theme.dot_size_sm * 2.0).rounded(theme.radius_full).bg(fill).border(theme.border_width_threadline).border_color(ring).cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.restyle(cx, |link| link.style.tint = tint)))
        });
        div().flex().flex_wrap().gap(theme.inline_gap).children(dots)
    }

    /// Changes the selected connection, if the change is valid.
    pub(super) fn restyle(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Connection)) {
        self.restyle_as("", cx, change);
    }

    /// As [`Self::restyle`]; changes of the same non-empty `run` in a row are one Undo step
    /// (typing a label).
    pub(super) fn restyle_as(&mut self, run: &'static str, cx: &mut Context<Self>, change: impl FnOnce(&mut Connection)) {
        let Some(mut link) = self.link.and_then(|id| self.spec()?.link(id).cloned()) else { return };
        change(&mut link);
        if self.spec().is_some_and(|spec| spec.check_link(&link).is_ok()) {
            let update = |spec: &mut crate::domain::canvas::CanvasSpec| {
                let _ = spec.update_link(link);
            };
            if run.is_empty() { self.edit(cx, update) } else { self.edit_run(run, cx, update) }
        }
    }
}
