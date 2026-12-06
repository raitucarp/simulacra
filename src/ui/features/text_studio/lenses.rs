//! The Lighting and Overlays tabs: pick a lens, read the stack's output tinted by it, with a
//! legend of what each tint means. Nothing here changes the text.

use super::readings::tab_heading;
use super::tinted::{kind_colour, tinted_text};
use super::{send, tr, StudioEvent, StudioTab, StudioView};
use crate::domain::text_ops::lens::lighting::Lighting;
use crate::domain::text_ops::lens::overlays::Overlay;
use crate::domain::text_ops::lens::{Mark, MarkKind};
use crate::ui::dev_ids;
use crate::ui::features::guides::{coach_mark, CoachMark};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Selectable, Sizable};
use gpui_kit::*;

/// Stable key of a kind (locale keys `studio.mark.<key>`).
fn kind_key(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Deviation => "deviation",
        MarkKind::Parallel => "parallel",
        MarkKind::Figure => "figure",
        MarkKind::Ground => "ground",
        MarkKind::Heat => "heat",
        MarkKind::Ease => "ease",
        MarkKind::Stress => "stress",
        MarkKind::Alliteration => "alliteration",
        MarkKind::Assonance => "assonance",
        MarkKind::Repetition => "repetition",
    }
}

fn lighting_kinds(lighting: Lighting) -> &'static [MarkKind] {
    match lighting {
        Lighting::Foregrounding => &[MarkKind::Deviation, MarkKind::Parallel],
        Lighting::FigureGround => &[MarkKind::Figure, MarkKind::Ground],
        Lighting::Salience => &[MarkKind::Heat],
    }
}

fn overlay_kinds(overlay: Overlay) -> &'static [MarkKind] {
    match overlay {
        Overlay::Readability => &[MarkKind::Ease],
        Overlay::Rhythm => &[MarkKind::Stress],
        Overlay::Sound => &[MarkKind::Alliteration, MarkKind::Assonance],
        Overlay::Repetition => &[MarkKind::Repetition],
    }
}

/// A row of lens buttons; `key` names each, `event` picks it.
fn picker<T: Copy + PartialEq>(all: &[T], current: T, key: fn(T) -> &'static str, group: &str, event: fn(T) -> StudioEvent, view: &StudioView) -> Div {
    let buttons = all.iter().map(|lens| {
        let name = key(*lens);
        Button::new(dev_ids::item(dev_ids::STUDIO_LENS, name)).ghost().small().selected(*lens == current).label(tr(&format!("studio.{group}.{name}"))).on_click(send(&view.on_event, event(*lens)))
    });
    div().flex().flex_wrap().gap(view.theme.spacing_3xs).children(buttons).children(coach_mark(CoachMark::StudioLenses, &view.theme))
}

fn legend(kinds: &[MarkKind], view: &StudioView) -> Div {
    let theme = &view.theme;
    let entries = kinds.iter().map(|kind| {
        let swatch = div().size(theme.dot_size_sm).rounded(theme.radius_full).bg(kind_colour(*kind, theme));
        let name = div().text_size(theme.font_size_2xs).text_color(theme.text_secondary).child(tr(&format!("studio.mark.{}", kind_key(*kind))));
        div().flex().items_center().gap(theme.inline_gap).child(swatch).child(name)
    });
    div().flex().flex_wrap().gap(theme.control_gap).children(entries)
}

/// The tab: heading, picker, what the lens shows, legend and the tinted text.
fn lens_tab(tab: StudioTab, picker: Div, about: String, kinds: &[MarkKind], marks: &[Mark], view: &StudioView) -> Div {
    let theme = &view.theme;
    let about = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(about);
    let text = tinted_text(dev_ids::STUDIO_LENS_TEXT, &view.run.output, marks, theme);
    div().flex().flex_col().gap(theme.stack_gap).child(tab_heading(tab, view)).child(picker).child(about).child(legend(kinds, view)).child(text)
}

pub(super) fn lighting_tab(view: &StudioView) -> Div {
    let picker = picker(&Lighting::ALL, view.lighting, Lighting::key, "lighting", StudioEvent::Lighting, view);
    let about = tr(&format!("studio.lighting.{}.about", view.lighting.key()));
    lens_tab(StudioTab::Lighting, picker, about, lighting_kinds(view.lighting), &view.lighting.marks(&view.run.output), view)
}

pub(super) fn overlays_tab(view: &StudioView) -> Div {
    let picker = picker(&Overlay::ALL, view.overlay, Overlay::key, "overlay", StudioEvent::Overlay, view);
    let about = tr(&format!("studio.overlay.{}.about", view.overlay.key()));
    lens_tab(StudioTab::Overlays, picker, about, overlay_kinds(view.overlay), &view.overlay.marks(&view.run.output), view)
}

#[cfg(test)]
mod tests {
    use super::{lighting_kinds, overlay_kinds, Lighting, Overlay};

    #[test]
    fn every_lens_names_the_kinds_it_marks() {
        let text = "The cat sat. The cat sang softly, softly, so sweetly. Extraordinary EVENTS happen.";
        for lighting in Lighting::ALL {
            assert!(lighting.marks(text).iter().all(|mark| lighting_kinds(lighting).contains(&mark.kind)), "{}", lighting.key());
        }
        for overlay in Overlay::ALL {
            assert!(overlay.marks(text).iter().all(|mark| overlay_kinds(overlay).contains(&mark.kind)), "{}", overlay.key());
        }
    }
}
