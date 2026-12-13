//! The Trash sheet (U-09): the deleted posts and documents of this network, newest first,
//! each with how long it is still kept and Restore; Empty Trash deletes them for good after
//! asking. An item is deleted for good on its own once its keeping period is over.

use super::events::{DataAction, DataEvent};
use super::sheet::{footer, sheet_frame, SheetParts};
use super::text::{format_time, tr};
use crate::domain::trash::{TrashKind, KEEP_DAYS};
use crate::theme::ThemeTokens;
use crate::ui::components::art_note;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{GuideKey, Illustration};
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
use gpui_kit::component::{Icon, Sizable, WindowExt};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::rc::Rc;

/// Lines of an item's title shown before it is cut.
const TITLE_LINES: usize = 2;

/// What the Trash sheet asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrashEvent {
    Open,
    /// Puts the item with this id back.
    Restore(String),
    /// Deletes every item for good (already confirmed).
    Empty,
    Close,
}

/// One item as the sheet lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashRow {
    pub id: String,
    pub title: String,
    pub kind: TrashKind,
    pub deleted_at: Timestamp,
    /// Whole days before it is deleted for good.
    pub days_left: i64,
}

fn send(on_event: &DataAction, event: TrashEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(DataEvent::Trash(event.clone()), window, cx)
}

/// Asks before emptying the Trash of its `count` items.
fn confirm_empty(count: usize, on_event: DataAction, window: &mut Window, cx: &mut App) {
    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_event = on_event.clone();
        alert
            .confirm()
            .title(tr("data.trash.empty_title"))
            .description(crate::i18n::t_count("data.trash.empty_desc", count))
            .ok_text(tr("data.trash.empty"))
            .ok_variant(ButtonVariant::Danger)
            .cancel_text(tr("data.trash.keep"))
            .on_ok(move |_, window, cx| {
                on_event(DataEvent::Trash(TrashEvent::Empty), window, cx);
                true
            })
    });
}

/// The icon and the kind label of an item.
const fn kind_look(kind: TrashKind) -> (LucideIcon, &'static str) {
    match kind {
        TrashKind::Post => (LucideIcon::MessageSquare, "data.trash.post"),
        TrashKind::Document => (LucideIcon::FileText, "data.trash.document"),
        TrashKind::Network => (LucideIcon::Network, "data.trash.network"),
        TrashKind::Examples => (LucideIcon::Eraser, "data.trash.examples"),
    }
}

fn row(item: &TrashRow, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let (icon, kind) = kind_look(item.kind);
    let kind = tr(kind);
    let title = if item.kind == TrashKind::Examples { tr("networks.examples_item") } else { item.title.clone() };
    let when = t!("data.trash.deleted", when = format_time(item.deleted_at)).to_string();
    let meta = format!("{kind} · {when} · {}", crate::i18n::t_count("data.trash.days_left", item.days_left.max(0) as usize));
    let restore = Button::new(SharedString::from(format!("{}-{}", dev_ids::TRASH_RESTORE, item.id))).ghost().xsmall().icon(Icon::new(LucideIcon::ArchiveRestore)).label(tr("data.trash.restore"));
    let text = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs)
        .child(div().text_size(theme.font_size_xs).line_clamp(TITLE_LINES).text_ellipsis().text_color(theme.text_primary).child(title))
        .child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(meta));
    div()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(Icon::new(icon).size(theme.icon_size_sm).text_color(theme.text_muted))
        .child(text)
        .child(restore.on_click(send(on_event, TrashEvent::Restore(item.id.clone()))))
}

/// The overlay.
pub fn render_trash_sheet(rows: &[TrashRow], on_event: DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let body = match rows.is_empty() {
        true => art_note(Illustration::scene(GuideKey::Saved), tr("data.trash.none"), theme),
        false => div().flex().flex_col().gap(theme.spacing_xs).children(rows.iter().map(|item| row(item, &on_event, theme))),
    };
    let (count, emptying) = (rows.len(), on_event.clone());
    let empty = Button::new(dev_ids::TRASH_EMPTY).danger().small().icon(Icon::new(LucideIcon::Trash)).label(tr("data.trash.empty")).disabled(rows.is_empty());
    let close = Button::new(dev_ids::TRASH_CLOSE).ghost().small().label(tr("data.close")).on_click(send(&on_event, TrashEvent::Close));
    let buttons = footer(theme).child(empty.on_click(move |_, window, cx| confirm_empty(count, emptying.clone(), window, cx))).child(close);
    let closing = on_event;
    let parts = SheetParts {
        dirty: false,
        id: dev_ids::TRASH_SHEET,
        icon: LucideIcon::Trash,
        title: tr("data.trash.title"),
        subtitle: Some(format!("{} · {}", crate::i18n::t_count("data.trash.count", count), crate::i18n::t_count("data.trash.kept_for", KEEP_DAYS as usize))),
        body,
        footer: buttons,
        on_close: Rc::new(move |w, cx| closing(DataEvent::Trash(TrashEvent::Close), w, cx)),
    };
    sheet_frame(parts, theme)
}
