//! Comprehensive Threads-style post item composition.

use crate::ui::components::keyboard_stop::spoken_excerpt;
use crate::ui::components::{DevId, KeyboardStop};
use super::actions::{render_action_bar, ActingMarks};
use super::checklist::render_post_content;
use super::consts::POST_ITEM_ID_PREFIX;
use super::controls::{collect_references, with_post_context_menu, PostCardHandlers};
use super::extras::render_post_extras;
use super::header::{render_author_row, render_repost_header};
use super::lookup::PostLookup;
use super::quote_card::render_quote_embed;
use super::surface::card_surface;
use super::threadline::{render_avatar_column, ThreadlineStyle};
use crate::domain::Post;
use crate::theme::ThemeTokens;
use crate::ui::features::media::render_post_media;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, AnyElement, Div, FocusHandle, InteractiveElement, IntoElement, MouseButton, ParentElement, Role, Styled};

/// Comprehensive Threads-style Post Molecule with tokenized layout, context-aware threadline,
/// attachment embeds (image & link), quote cards, repost header, click-to-focus inspection,
/// and the overflow / references / share controls.
pub fn render_post_item<L: PostLookup>(
    post: &Post,
    lookup: L,
    theme: &ThemeTokens,
    is_focused: bool,
    threadline_style: ThreadlineStyle,
    handlers: PostCardHandlers,
) -> AnyElement {
    let (effective_post, is_instant_repost) = resolve_effective_post(post, &lookup);
    if let Some(row) = super::feeling_row::render_feeling_row(effective_post, lookup.author_of(effective_post), theme, is_focused, &handlers) {
        return row.into_any_element(); // M3: a feeling is one distinct line
    }
    let surface = card_surface(effective_post.extras.tint, is_focused, theme);
    let hover_bg = surface.hover;
    let has_repost_header = post.repost_id.is_some();
    let on_select = handlers.on_select.clone();
    let menu_handlers = handlers.clone();
    let author = lookup.author_of(effective_post).name.clone();

    let card = div()
        .dev_id(format!("{POST_ITEM_ID_PREFIX}{}", post.id))
        .w_full()
        .px(theme.panel_padding)
        .bg(surface.background)
        .hover(move |s| s.bg(hover_bg))
        .border_b(theme.border_width_hairline)
        .when(surface.edge.is_some(), |card| card.border_l(theme.border_width_threadline))
        .border_color(surface.rule)
        .cursor_default()
        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| on_select(window, cx))
        .flex()
        .items_start()
        .gap(theme.spacing_md)
        .child(render_avatar_column(effective_post, lookup.author_of(effective_post), threadline_style, has_repost_header, theme))
        .child(render_content_column(post, effective_post, is_instant_repost, lookup, theme, handlers));
    let card = with_roving_focus(card, menu_handlers.focus.as_ref(), effective_post, author, theme);
    // M1: the "…" menu's spec on right-click too (timeline, inspector root and replies).
    with_post_context_menu(card, effective_post, &menu_handlers).into_any_element()
}

/// P14: the card the stream's keyboard stands on holds its roving focus, shows the focus ring
/// and is announced by its first words (a locked post by its author alone).
fn with_roving_focus<E: KeyboardStop>(card: E, focus: Option<&FocusHandle>, post: &Post, author: String, theme: &ThemeTokens) -> E {
    let Some(focus) = focus else { return card };
    let name = if post.is_locked() { author } else { spoken_excerpt(&post.content) };
    card.track_focus(focus).focus_ring(theme).role(Role::Article).aria_label(name)
}

/// Resolves the original thought an instant repost wraps (same rule as the action target).
fn resolve_effective_post<'a, L: PostLookup>(post: &'a Post, lookup: &'a L) -> (&'a Post, bool) {
    if !post.is_instant_repost() {
        return (post, false);
    }
    match lookup.find_post(post.action_target_id()) {
        Some(target) => (target, true),
        None => (post, false),
    }
}

/// Right column: repost header, author info, body, attachments, quote, and action bar.
fn render_content_column<L: PostLookup>(
    post: &Post,
    effective: &Post,
    is_instant_repost: bool,
    lookup: L,
    theme: &ThemeTokens,
    handlers: PostCardHandlers,
) -> Div {
    let refs = collect_references(effective, lookup);
    div()
        .flex_1()
        .min_w_0().when_some(handlers.measure, |column, measure| column.max_w(measure)) // U-37: the reading measure
        .py(theme.spacing_md)
        .flex().flex_col()
        .gap(theme.spacing_xs)
        .when(post.repost_id.is_some(), |this| this.child(render_repost_header(&lookup.author_of(post).name, theme)))
        .child(render_author_row(effective, lookup.author_of(effective), is_instant_repost, theme, &handlers))
        .children(super::idea_lines::idea_lines(effective, lookup, theme, &handlers)) // N3, N6–N10
        .children(super::anchor_line::render_anchor_line(effective, lookup, theme)) // N2: the passage a margin reply answers
        .child(
            div()
                .w_full()
                .min_w_0()
                .py(theme.spacing_2xs)
                .child(match handlers.lock.as_ref().filter(|_| effective.is_locked()) {
                    Some(lock) => super::locked::render_locked_body(lock, lookup, theme, &handlers.links.scoped(effective.id.to_string())), // X4: the placeholder, or the text unlocked this session
                    None => super::translation_line::render_translated_body(effective, lookup, theme, &handlers).unwrap_or_else(|| render_post_content(effective, lookup, theme, &handlers.links.scoped(effective.id.to_string()), super::checklist::todo_toggle(handlers.data.as_ref()))), // D5, D6; N20: or its translation
                }),
        )
        .children(crate::ui::features::properties::render_property_block(effective, lookup, theme, &handlers)).children(crate::ui::features::frames::frame_card(effective, lookup.store().map_or(0, |store| store.frame_pieces(&effective.id).len()), handlers.data.as_ref().map(|data| &data.on_event), theme)) // frames; post properties
        .children(super::pinned_card::render_pinned_quote(effective, lookup, theme)) // N7
        .children(super::media_lines::media_lines(effective, theme, &handlers)).children(super::made_chip::made_chip(effective, &lookup, theme, &handlers)) // N11, N12; U-15: AI text in a post of the user's
        .children(render_post_extras(&effective.extras, theme, handlers.links.on_source.as_ref()))
        .children(render_post_media(effective, lookup, theme, handlers.links.on_media.as_ref(), handlers.links.on_relink.as_ref()))
        .when_some(effective.quote_id.as_ref(), |this, quote_id| {
            this.child(render_quote_embed(quote_id.as_str(), lookup, handlers.on_open_post.clone(), &handlers.links, theme))
        })
        .children(handlers.reactions.as_ref().and_then(|controls| crate::ui::features::reactions::render_reaction_bar(&controls.post_id, &controls.chips, &controls.on_event, theme)))
        .child(render_action_bar(effective, (lookup.author_of(effective), acting_marks(effective, &lookup)), refs, theme, &handlers))
}

/// What the acting persona did to `post` (U-60); nothing outside a store.
fn acting_marks<L: PostLookup>(post: &Post, lookup: &L) -> ActingMarks {
    lookup.store().map_or_else(ActingMarks::default, |state| ActingMarks { liked: state.is_liked(&post.id), reposted: state.is_reposted(&post.id) })
}
