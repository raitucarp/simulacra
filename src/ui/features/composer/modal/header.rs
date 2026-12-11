//! Modal header: cancel action, mode title over who will see the post, and the "more options"
//! menu.

use super::super::consts::{MODAL_CANCEL_BTN_ID, MODAL_MORE_BTN_ID};
use super::{ComposerModalView, ModalActionCallback};
use crate::ui::components::{icon_button, KeyboardStop};
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSection, MenuSpec, MenuText};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::*;
use rust_i18n::t;

impl ComposerModalView {
    pub(super) fn header(&self) -> Div {
        let theme = &self.theme;
        div()
            .w_full()
            .h(theme.feed_header_height)
            .px(theme.panel_padding)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border)
            .flex()
            .items_center()
            .justify_between()
            .child(self.cancel_button())
            .child(self.title_block())
            .child(div().flex().items_center().gap(theme.spacing_2xs).children(coach_mark(CoachMark::Composer, theme)).child(self.more_options_button()))
    }

    /// The mode title over the audience line ("Visible to members of this network"), which the
    /// crowded footer used to cut to "…".
    fn title_block(&self) -> Div {
        let theme = &self.theme;
        let title = div()
            .font_family(theme.font_family_display.clone())
            .font_weight(FontWeight::BOLD)
            .text_size(theme.font_size_base)
            .text_color(theme.text_primary)
            .child(self.title_text());
        let audience = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("composer.post_options").to_string());
        div().flex().flex_col().items_center().child(title).child(audience)
    }

    fn cancel_button(&self) -> Stateful<Div> {
        let theme = &self.theme;
        let on_close_cancel = self.callbacks.on_close.clone();
        div()
            .id(MODAL_CANCEL_BTN_ID)
            .cursor_pointer()
            .text_size(theme.font_size_sm)
            .text_color(theme.text_secondary)
            .hover(move |s| s.text_color(theme.text_primary))
            .min_h(theme.hit_target_min)
            .flex()
            .items_center()
            .pressable(theme, t!("composer.cancel").to_string(), on_close_cancel)
            .child(t!("composer.cancel").to_string())
    }

    /// "…" menu: add a post to the thread; attach a link (ticked while its field is open),
    /// pick an image, insert a hashtag.
    fn more_options_button(&self) -> impl IntoElement {
        let (callbacks, link_open) = (self.callbacks.clone(), self.is_link_input_open);
        let state = MenuState { editing: self.is_editing(), feeling: self.feeling.is_some(), previewing: self.preview };
        icon_button(MODAL_MORE_BTN_ID, LucideIcon::MoreHorizontal, t!("composer.more_options").to_string())
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, window, cx| render_menu(menu, &more_options_spec(&callbacks, link_open, state), window, cx))
    }
}

/// What the "More options" menu depends on besides the callbacks.
#[derive(Debug, Clone, Copy)]
pub(super) struct MenuState {
    pub editing: bool,
    pub feeling: bool,
    pub previewing: bool,
}

/// The composer's "More options" menu. While a feeling is being posted its entries, which act
/// on the draft set aside, are greyed out (U-05); while previewing, so are those that would
/// change text the preview hides, and an edit (one post) offers no "Add to thread" (U-06).
pub(super) fn more_options_spec(callbacks: &super::ModalCallbacks, link_open: bool, state: MenuState) -> MenuSpec {
    let item = |key, icon, action| draft_item(menu_item(key, icon, action), state.feeling);
    let unseen = |entry: MenuItem| if state.previewing && !state.feeling { entry.disabled_because(MenuText::key("composer.preview.not_now")) } else { entry };
    let add = (!state.editing).then(|| unseen(item("composer.add_to_thread", LucideIcon::Plus, &callbacks.on_add_draft)));
    let thread = MenuSection::new().entry_opt(add);
    let attach = MenuSection::new()
        .entry(item("composer.attach_link", LucideIcon::Link2, &callbacks.on_toggle_link).checked(link_open))
        .entry(item("composer.pick_image", LucideIcon::Image, &callbacks.on_pick_image))
        .entry(unseen(item("composer.insert_tag", LucideIcon::Hash, &callbacks.on_insert_tag)));
    let studio = MenuSection::new().entry_opt(state.editing.then(|| menu_item("composer.text_studio", LucideIcon::Sliders, &callbacks.on_text_studio)));
    MenuSpec::new().section(thread).section(attach).section(studio)
}

/// `item`, greyed out with the reason while a feeling is being posted.
fn draft_item(item: MenuItem, feeling: bool) -> MenuItem {
    if feeling { item.disabled_because(MenuText::key("composer.feeling.not_now")) } else { item }
}

fn menu_item(key: &'static str, icon: LucideIcon, action: &ModalActionCallback) -> MenuItem {
    let action = action.clone();
    MenuItem::new(key, MenuText::key(key)).icon(icon).on_click(move |window, cx| action(window, cx))
}
