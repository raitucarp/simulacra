//! A capture shown larger, over the screen. A click or Escape closes it.

use crate::docs::bundle::{shot_asset, shots};
use crate::domain::media::{fit_within, ImageSize};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::panel::DocsPanel;
use gpui_kit::*;

impl DocsPanel {
    pub(super) fn render_zoom(&self, send: &Send, width: Option<Pixels>, window: &Window) -> Option<impl IntoElement> {
        let (id, alt) = self.zoom.as_ref()?;
        let (info, asset) = shots().get(id).copied().zip(shot_asset(id, self.theme.mode.is_dark()))?;
        let (theme, send) = (&self.theme, send.clone());
        let margin = theme.lightbox_inset * 2.0;
        let (window, tops) = (window.viewport_size(), theme.titlebar_height);
        let room = size(width.unwrap_or(window.width), window.height - tops);
        let (width, height) = fit_within(ImageSize::new(info.width, info.height), (f32::from(room.width - margin), f32::from(room.height - margin - theme.lightbox_button_size)));
        let image = img(SharedString::from(asset)).flex_none().w(px(width)).h(px(height)).rounded(theme.radius_md);
        let caption = div().max_w(theme.reader_measure_wide_width).text_size(theme.font_size_sm).text_color(theme.text_secondary).text_center().child(alt.clone());
        Some(
            div()
                .image_cache(self.images.clone())
                .dev_id(dev_ids::DOCS_ZOOM)
                .role(Role::Dialog)
                .aria_label(alt.clone())
                .absolute()
                .inset_0()
                .occlude()
                .bg(theme.bg_app)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(theme.spacing_sm)
                .p(theme.panel_padding)
                .cursor_pointer()
                .on_click(move |_, window, cx| send(DocsAction::CloseZoom, window, cx))
                .child(image)
                .child(caption),
        )
    }
}
