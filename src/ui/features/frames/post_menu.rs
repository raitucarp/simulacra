//! Organize ▸ Frame ▸ in a post's menu. On a frame: open its board, ask agents to fill it in.
//! On a piece: open its board, Move to ▸, make it a to-do, take it off the board. On any other
//! post, while a frame was opened this session: Add to “…” ▸ its places (a link, not a copy).

use super::menus::{piece_menu, PieceTarget};
use super::FrameEvent;
use crate::domain::frames::{move_targets, output_of, ToolKey};
use crate::domain::{Post, PostId};
use crate::state::AppState;
use crate::ui::features::data::{DataAction, DataControls, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

/// What a post is to Frames, for its menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameFacts {
    /// The post is a frame using this tool.
    Frame(ToolKey),
    /// The post is a piece of a frame.
    Piece(PieceTarget),
}

/// The frame facts of `post` in `state`.
pub fn frame_facts(post: &Post, state: &AppState) -> Option<FrameFacts> {
    if let Some(spec) = post.kind.frame() {
        return Some(FrameFacts::Frame(spec.tool));
    }
    let (frame, place) = state.frame_of_piece(post)?;
    let tool = state.frame(&frame)?.1.tool;
    let to_do = output_of(tool, &place).is_some();
    Some(FrameFacts::Piece(PieceTarget { frame, tool, piece: post.id.clone(), place, to_do }))
}

fn item(id: impl Into<gpui_kit::SharedString>, key: &str, icon: LucideIcon, event: FrameEvent, on_event: &DataAction) -> MenuItem {
    let on_event = on_event.clone();
    MenuItem::new(id, MenuText::key(key.to_string())).icon(icon).on_click(move |window, cx| on_event(DataEvent::Frame(event.clone()), window, cx))
}

fn open_item(frame: &PostId, on_event: &DataAction) -> MenuItem {
    item(ids::FRAME_OPEN, "frames.piece.open", LucideIcon::LayoutGrid, FrameEvent::Open(frame.clone()), on_event)
}

/// Add to “<question>” ▸ every place of the frame last opened.
fn add_to(controls: &DataControls) -> Option<Submenu> {
    let (frame, tool, title) = controls.ideas.last_frame.clone()?;
    if frame == controls.post_id || controls.locked {
        return None;
    }
    let items: Vec<MenuItem> = move_targets(tool).map(|region| {
        let event = FrameEvent::Link { frame: frame.clone(), post: controls.post_id.clone(), place: region.place.clone() };
        let on_event = controls.on_event.clone();
        MenuItem::new(format!("{}{}", ids::FRAME_ADD_PREFIX, region.key), MenuText::key(format!("frames.tool.{}.place.{}.name", tool.key(), region.key))).icon(LucideIcon::ArrowRight).on_click(move |window, cx| on_event(DataEvent::Frame(event.clone()), window, cx))
    }).collect();
    let label = MenuText::keyed("frames.menu.add_to", rust_i18n::t!("frames.menu.add_to", title = title).to_string());
    (!items.is_empty()).then(|| Submenu::new(ids::FRAME_ADD, label, MenuSpec::of(items)).icon(LucideIcon::Link2))
}

/// The Frame ▸ submenu of the post `controls` describe, when it has one.
pub fn frame_submenu(controls: &DataControls) -> Option<Submenu> {
    let spec = match &controls.facts.frame {
        Some(FrameFacts::Frame(_)) => {
            let ask = item(ids::FRAME_ASK, "frames.board.ask", LucideIcon::Sparkles, FrameEvent::AskAgents { frame: controls.post_id.clone(), place: None }, &controls.on_event);
            MenuSpec::new().section(MenuSection::new().entry(open_item(&controls.post_id, &controls.on_event)).entry(ask))
        }
        Some(FrameFacts::Piece(target)) => {
            let menu = piece_menu(target, &controls.on_event);
            MenuSpec { sections: std::iter::once(MenuSection::new().entry(open_item(&target.frame, &controls.on_event))).chain(menu.sections).collect(), ..menu }
        }
        None => MenuSpec::new().section(MenuSection::new().entry_opt(add_to(controls))),
    };
    let filled = spec.entries().next().is_some();
    filled.then(|| Submenu::new(ids::FRAME, MenuText::key("frames.menu.frame"), spec).icon(LucideIcon::LayoutGrid))
}
