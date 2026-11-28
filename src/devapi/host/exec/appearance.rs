//! `appearance.*`: theme mode, palette, density, type scale, language and reduced motion, applied
//! the way the Settings window applies them (and saved the same way).

use super::window::with_view;
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use crate::i18n::Language;
use crate::theme::registry::ThemeRegistry;
use crate::theme::{AppearanceMode, Density, PaletteMode, TypeScale};
use crate::ui::features::shell::AppView;
use gpui_kit::{Context, Window};
use serde_json::{json, Value};

/// The appearance as `appearance.get` reports it.
pub fn describe(view: &AppView) -> Value {
    let settings = &view.state.theme_settings;
    let mut palettes: Vec<String> = ThemeRegistry::global().all().iter().map(|palette| palette.id.clone()).collect();
    palettes.extend(settings.custom.iter().map(|palette| palette.id.clone()));
    json!({
        "mode": settings.appearance.id(), "palette": settings.preset_id, "density": settings.density.id(), "typeScale": settings.type_scale.id(),
        "locale": view.state.preferences().general.language.code(), "reducedMotion": view.state.preferences().appearance.reduced_motion,
        "palettes": palettes,
        "modes": AppearanceMode::ALL.iter().map(|mode| mode.id()).collect::<Vec<_>>(),
        "densities": Density::ALL.iter().map(|step| step.id()).collect::<Vec<_>>(),
        "locales": Language::ALL.iter().map(|language| language.code()).collect::<Vec<_>>(),
    })
}

pub fn call(name: &str, params: &Params, cx: &mut gpui_kit::App) -> DevResult<Value> {
    with_view(cx, |view, window, cx| {
        if name == "appearance.set" {
            set(view, params, window, cx)?;
        }
        Ok(describe(view))
    })
}

fn set(view: &mut AppView, params: &Params, window: &mut Window, cx: &mut Context<AppView>) -> DevResult<()> {
    let system = PaletteMode::of_window(window.appearance());
    let mut settings = view.state.theme_settings.clone();
    if let Some(id) = params.str("palette") {
        if settings.palette(id).is_none() {
            return Err(DevError::invalid_params(format!("no palette `{id}`; appearance.get lists them")));
        }
        settings.select(id);
        settings.follow_active_palette(system);
    }
    if let Some(id) = params.str("mode") {
        let mode = AppearanceMode::from_id(id).ok_or_else(|| DevError::invalid_params(format!("mode is dark, light or system, not `{id}`")))?;
        settings.set_appearance(mode, system);
    }
    if let Some(id) = params.str("density") {
        settings.density = Density::from_id(id).ok_or_else(|| DevError::invalid_params(format!("density is compact, comfortable or cozy, not `{id}`")))?;
    }
    if let Some(id) = params.str("typeScale") {
        settings.type_scale = TypeScale::from_id(id).ok_or_else(|| DevError::invalid_params(format!("type scale is small, default or large, not `{id}`")))?;
    }
    view.apply_theme_everywhere(settings, window, cx);
    if let Some(code) = params.str("locale") {
        let language = Language::ALL.iter().copied().find(|language| language.code() == code).ok_or_else(|| DevError::invalid_params(format!("no language `{code}`")))?;
        view.switch_language(language, cx);
    }
    if let Some(reduced) = params.bool("reducedMotion") {
        let mut prefs = view.state.preferences().clone();
        prefs.appearance.reduced_motion = reduced;
        view.apply_preferences(prefs, window, cx);
    }
    Ok(())
}
