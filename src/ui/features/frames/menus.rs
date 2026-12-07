//! Frames in menus. Post menu › Think ▸ lists the four families, each a short nested tree
//! ([`TREE`]: every level at most five entries); only ready tools show, and a group or family
//! with none is left out, so no entry does nothing. A piece's menu moves it (Move to ▸), turns
//! it into a to-do, or takes it off the board.

use super::{labels, FrameEvent};
use crate::domain::frames::{move_targets, place_key, region_mode, Family, PieceOutput, Place, ToolKey};
use crate::domain::PostId;
use crate::ui::features::data::{DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuEntry, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};
use ToolKey as T;

/// A place in the menu tree: a tool, or a named group of entries.
#[derive(Debug, Clone, Copy)]
pub enum Node {
    Tool(ToolKey),
    /// `frames.menu.<key>`, its entries.
    Group(&'static str, &'static [Node]),
}

use Node::{Group, Tool};

const DECIDE: &[Node] = &[
    Group("prioritise", &[Tool(T::Eisenhower), Tool(T::ImpactEffort)]),
    Group("choose", &[Tool(T::DecisionMatrix), Tool(T::HardChoice), Tool(T::SixHats)]),
    Group("situation", &[Tool(T::Cynefin), Tool(T::OodaLoop), Tool(T::SpeedOrQuality)]),
    Group("ahead", &[Tool(T::SecondOrder), Tool(T::Inversion)]),
];
const SOLVE: &[Node] = &[
    Group("cause", &[Tool(T::FirstPrinciples), Tool(T::Ishikawa)]),
    Group("break_down", &[Tool(T::IssueTree), Tool(T::AbstractionLadder)]),
    Group("ideas", &[Tool(T::ZwickyBox), Tool(T::ProductiveThinking)]),
    Tool(T::ConflictResolution),
];
const SYSTEM: &[Node] = &[Tool(T::Iceberg), Tool(T::ConnectionCircles), Tool(T::ConceptMap), Group("loop", &[Tool(T::BalancingLoop), Tool(T::ReinforcingLoop)])];
const SAY: &[Node] = &[Tool(T::MintoPyramid), Tool(T::Sbi), Tool(T::LadderOfInference)];

/// Every family's tree, in menu order. Each tool sits in exactly one place.
pub const TREE: [(Family, &[Node]); 4] = [(Family::Decide, DECIDE), (Family::Solve, SOLVE), (Family::System, SYSTEM), (Family::Say, SAY)];

fn family_icon(family: Family) -> LucideIcon {
    match family {
        Family::Decide => LucideIcon::Scale,
        Family::Solve => LucideIcon::Lightbulb,
        Family::System => LucideIcon::Network,
        Family::Say => LucideIcon::MessageSquareQuote,
    }
}

fn frame_item(id: impl Into<gpui_kit::SharedString>, label: MenuText, icon: LucideIcon, event: FrameEvent, on_event: &DataAction) -> MenuItem {
    let on_event = on_event.clone();
    MenuItem::new(id, label).icon(icon).on_click(move |window, cx| on_event(DataEvent::Frame(event.clone()), window, cx))
}

/// The entries of `nodes` with a ready tool, each starting a frame about `post`.
fn entries(nodes: &[Node], post: &PostId, on_event: &DataAction) -> Vec<MenuEntry> {
    nodes.iter().filter_map(|node| match node {
        Tool(tool) => tool.is_ready().then(|| {
            let label = MenuText::keyed(format!("frames.tool.{}.name", tool.key()), labels::tool_name(*tool));
            frame_item(format!("{}{}", ids::FRAME_TOOL_PREFIX, tool.key()), label, LucideIcon::LayoutGrid, FrameEvent::Start { tool: *tool, about: post.clone() }, on_event).into()
        }),
        Group(key, nodes) => {
            let inner = entries(nodes, post, on_event);
            (!inner.is_empty()).then(|| Submenu::new(format!("{}{key}", ids::FRAME_GROUP_PREFIX), MenuText::key(format!("frames.menu.{key}")), MenuSpec::new().section(MenuSection::new().entries(inner))).into())
        }
    }).collect()
}

/// Decide ▸ · Solve ▸ · See the system ▸ · Say it clearly ▸, each with its ready tools.
pub fn family_submenus(post: &PostId, on_event: &DataAction) -> Vec<Submenu> {
    TREE.iter().filter_map(|(family, nodes)| {
        let inner = entries(nodes, post, on_event);
        let label = MenuText::key(format!("frames.family.{}", family.key()));
        (!inner.is_empty()).then(|| Submenu::new(format!("{}{}", ids::FRAME_FAMILY_PREFIX, family.key()), label, MenuSpec::new().section(MenuSection::new().entries(inner))).icon(family_icon(*family)))
    }).collect()
}

/// A piece, as its menu acts on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceTarget {
    pub frame: PostId,
    pub tool: ToolKey,
    pub piece: PostId,
    pub place: Place,
    /// What its place can turn it into (a to-do, a drafted reply).
    pub output: Option<PieceOutput>,
}

/// Move to ▸ every other place of the board in the piece's mode (a tool worked two ways keeps
/// each mode's pieces apart).
pub fn move_submenu(target: &PieceTarget, on_event: &DataAction) -> Option<Submenu> {
    let mode = place_key(target.tool, &target.place).and_then(|key| region_mode(target.tool, key));
    let same_mode = |key: &str| mode.is_none() || region_mode(target.tool, key) == mode;
    let items: Vec<MenuItem> = move_targets(target.tool).filter(|region| region.place != target.place && same_mode(region.key)).map(|region| {
        let label = MenuText::keyed(format!("frames.tool.{}.place.{}.name", target.tool.key(), region.key), labels::region_name(target.tool, region.key));
        frame_item(format!("{}{}", ids::FRAME_MOVE_PREFIX, region.key), label, LucideIcon::ArrowRight, FrameEvent::Move { frame: target.frame.clone(), piece: target.piece.clone(), place: region.place.clone() }, on_event)
    }).collect();
    (!items.is_empty()).then(|| Submenu::new(ids::FRAME_MOVE, MenuText::key("frames.piece.move_to"), MenuSpec::of(items)).icon(LucideIcon::ArrowRight))
}

/// What the piece's place makes of it: Make it a to-do, or Draft the feedback.
fn output_item(target: &PieceTarget, on_event: &DataAction) -> Option<MenuItem> {
    let (frame, piece) = (target.frame.clone(), target.piece.clone());
    match target.output? {
        PieceOutput::Todo { .. } => Some(frame_item(ids::FRAME_TODO, MenuText::key("frames.piece.todo"), LucideIcon::ListChecks, FrameEvent::Todo { frame, piece }, on_event)),
        PieceOutput::Reply => Some(frame_item(ids::FRAME_DRAFT, MenuText::key("frames.piece.draft"), LucideIcon::MessageSquareQuote, FrameEvent::Draft { frame, piece }, on_event)),
    }
}

/// Move to ▸, what the piece can become, then Take off the board.
pub fn piece_menu(target: &PieceTarget, on_event: &DataAction) -> MenuSpec {
    let todo = output_item(target, on_event);
    let remove = frame_item(ids::FRAME_REMOVE, MenuText::key("frames.piece.remove"), LucideIcon::Minus, FrameEvent::Remove { frame: target.frame.clone(), piece: target.piece.clone() }, on_event);
    MenuSpec::new().section(MenuSection::new().entry_opt(move_submenu(target, on_event)).entry_opt(todo)).section(MenuSection::new().entry(remove))
}
