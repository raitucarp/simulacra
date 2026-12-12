//! The canvas's menus, all short and nested: the canvas switcher (recent canvases, New ▸
//! templates, Rename), Arrange ▸, the View menu (zoom, then which aids show), and the
//! right-click menus of a card and of the board.

use super::events::CanvasEvent;
use super::ops::{Aid, Arrange};
use super::panel::CanvasPanel;
use crate::domain::canvas::Template;
use crate::domain::post::Tint;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText, Submenu};
use gpui_kit::*;

type Panel = WeakEntity<CanvasPanel>;

/// An item that runs `run` on the panel.
pub(super) fn act(id: impl Into<SharedString>, key: &'static str, icon: LucideIcon, panel: &Panel, run: impl Fn(&mut CanvasPanel, &mut Context<CanvasPanel>) + 'static) -> MenuItem {
    let panel = panel.clone();
    MenuItem::new(id, MenuText::key(key)).icon(icon).on_click(move |_, cx| {
        let _ = panel.update(cx, |this, cx| run(this, cx));
    })
}

/// An item that runs `run` on the panel with the window (to show a toast).
fn act_in(id: impl Into<SharedString>, key: &'static str, icon: LucideIcon, panel: &Panel, run: fn(&mut CanvasPanel, &mut Window, &mut Context<CanvasPanel>)) -> MenuItem {
    let panel = panel.clone();
    MenuItem::new(id, MenuText::key(key)).icon(icon).on_click(move |window, cx| {
        let _ = panel.update(cx, |this, cx| run(this, window, cx));
    })
}

const fn template_icon(template: Template) -> LucideIcon {
    match template {
        Template::ResearchBoard => LucideIcon::FlaskConical,
        Template::LiteratureMap => LucideIcon::Library,
        Template::ArgumentWeb => LucideIcon::Scale,
        Template::CharacterWeb => LucideIcon::UsersRound,
    }
}

/// New ▸ blank, then each starter board.
pub(super) fn new_submenu(panel: &Panel) -> Submenu {
    let blank = act("canvas.new.blank", "canvas.new.blank", LucideIcon::Plus, panel, |_, cx| cx.emit(CanvasEvent::New(None)));
    let starters = Template::ALL.iter().map(|&template| {
        let key = format!("canvas.template.{}.name", template.key());
        let panel = panel.clone();
        MenuItem::new(format!("canvas.new.{}", template.key()), MenuText::key(key)).icon(template_icon(template)).on_click(move |_, cx| {
            let _ = panel.update(cx, |_, cx| cx.emit(CanvasEvent::New(Some(template))));
        })
    });
    let spec = MenuSpec::new().section(MenuSection::new().entry(blank)).section(MenuSection::labelled("canvas.new.starters").entries(starters));
    Submenu::new("canvas.new", MenuText::key("canvas.new.title"), spec).icon(LucideIcon::Plus)
}

/// The switcher: recent canvases, New ▸ and Rename.
pub(super) fn canvases_menu(this: &CanvasPanel, panel: &Panel) -> MenuSpec {
    let open = this.canvas_id().cloned();
    let recent = this.data.canvases.iter().take(8).map(|(id, name)| {
        let (panel, target) = (panel.clone(), id.clone());
        MenuItem::new(format!("canvas.open.{id}"), MenuText::plain(name.clone())).icon(LucideIcon::Map).checked(open.as_ref() == Some(id)).on_click(move |_, cx| {
            let _ = panel.update(cx, |_, cx| cx.emit(CanvasEvent::Switch(target.clone())));
        })
    });
    let rename = open.is_some().then(|| act("canvas.rename", "canvas.rename", LucideIcon::PenLine, panel, |this, cx| this.ask(cx, CanvasEvent::Rename)));
    MenuSpec::new().section(MenuSection::labelled("canvas.menu.recent").entries(recent)).section(MenuSection::new().entry(new_submenu(panel)).entry_opt(rename))
}

pub(super) fn arrange_submenu(panel: &Panel) -> Submenu {
    Submenu::new("canvas.arrange", MenuText::key("canvas.arrange.title"), arrange_spec(panel)).icon(LucideIcon::LayoutGrid)
}

/// Grid, tidy and radial.
pub(super) fn arrange_spec(panel: &Panel) -> MenuSpec {
    MenuSpec::new().section(
        MenuSection::new()
            .entry(act("canvas.arrange.grid", "canvas.arrange.grid", LucideIcon::LayoutGrid, panel, |this, cx| this.arrange(Arrange::Grid, cx)))
            .entry(act("canvas.arrange.tidy", "canvas.arrange.tidy", LucideIcon::LayoutGrid, panel, |this, cx| this.arrange(Arrange::Tidy, cx)))
            .entry(act("canvas.arrange.radial", "canvas.arrange.radial", LucideIcon::Atom, panel, |this, cx| this.arrange(Arrange::Radial, cx))),
    )
}

/// Zoom, then the aids that can be shown.
pub(super) fn view_menu(this: &CanvasPanel, panel: &Panel) -> MenuSpec {
    let zoom = MenuSection::new()
        .entry(act("canvas.zoom.fit", "canvas.zoom.fit", LucideIcon::Maximize2, panel, CanvasPanel::zoom_to_fit))
        .entry(act("canvas.zoom.selection", "canvas.zoom.selection", LucideIcon::Target, panel, CanvasPanel::zoom_to_selection));
    let aids = [(Aid::Shelf, "canvas.aid.shelf", LucideIcon::PanelLeft), (Aid::Minimap, "canvas.aid.minimap", LucideIcon::Map), (Aid::Outline, "canvas.aid.outline", LucideIcon::ListTree), (Aid::Snap, "canvas.aid.snap", LucideIcon::Rows3)];
    let aids = aids.map(|(aid, key, icon)| act(key, key, icon, panel, move |this, cx| this.toggle(aid, cx)).checked(this.is_on(aid)));
    MenuSpec::new().section(zoom).section(MenuSection::labelled("canvas.menu.show").entries(aids))
}

fn colour_submenu(panel: &Panel) -> Submenu {
    let none = act("canvas.colour.none", "canvas.colour.none", LucideIcon::CircleX, panel, |this, cx| this.tint_selection(None, cx));
    let tints = Tint::ALL.iter().map(|&tint| {
        let panel = panel.clone();
        MenuItem::new(format!("canvas.colour.{}", tint.key()), MenuText::key(format!("composer.tint.{}", tint.key()))).icon(LucideIcon::Palette).on_click(move |_, cx| {
            let _ = panel.update(cx, |this, cx| this.tint_selection(Some(tint), cx));
        })
    });
    Submenu::new("canvas.colour", MenuText::key("canvas.colour.title"), MenuSpec::new().section(MenuSection::new().entry(none).entries(tints))).icon(LucideIcon::Palette)
}

/// The right-click menu of the selected cards; a frame's offers "Open board" first.
pub(super) fn card_menu(panel: &Panel, frame: bool) -> MenuSpec {
    let board = frame.then(|| act("canvas.card.open_board", "frames.card.open", LucideIcon::LayoutGrid, panel, |this, cx| this.selection.first().cloned().into_iter().for_each(|post| cx.emit(CanvasEvent::OpenFrame(post)))));
    let open = act("canvas.card.open", "canvas.card.open", LucideIcon::ExternalLink, panel, |this, cx| {
        if let Some(post) = this.selection.first().cloned() {
            cx.emit(CanvasEvent::OpenPost(post));
        }
    });
    let expand = act("canvas.card.expand", "canvas.card.expand", LucideIcon::Network, panel, |this, cx| {
        if let Some(post) = this.selection.first().cloned() {
            cx.emit(CanvasEvent::Expand(post));
        }
    });
    let fold = act("canvas.card.fold", "canvas.card.fold", LucideIcon::Minimize2, panel, CanvasPanel::toggle_collapse);
    let group = act("canvas.group.add", "canvas.group.around", LucideIcon::Shapes, panel, |this, cx| this.add_group(this.context_at, cx));
    let remove = act_in("canvas.card.remove", "canvas.card.remove", LucideIcon::Trash, panel, CanvasPanel::remove_selected).destructive();
    MenuSpec::new().section(MenuSection::new().entry_opt(board).entry(open).entry(expand).entry(fold)).section(MenuSection::new().entry(colour_submenu(panel)).entry(group).entry(arrange_submenu(panel))).section(MenuSection::new().entry(remove))
}

/// The right-click menu of the empty board.
pub(super) fn board_menu(panel: &Panel) -> MenuSpec {
    let sticky = act("canvas.sticky.add", "canvas.sticky.here", LucideIcon::StickyNote, panel, |this, cx| {
        let at = this.context_at;
        this.ask(cx, |_| CanvasEvent::AddSticky(at));
    });
    let group = act("canvas.group.add", "canvas.group.here", LucideIcon::Shapes, panel, |this, cx| this.add_group(this.context_at, cx));
    let fit = act("canvas.zoom.fit", "canvas.zoom.fit", LucideIcon::Maximize2, panel, CanvasPanel::zoom_to_fit);
    MenuSpec::new().section(MenuSection::new().entry(sticky).entry(group)).section(MenuSection::new().entry(arrange_submenu(panel)).entry(fit))
}
