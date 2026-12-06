//! Icons: the operators' icon keys (Lucide names) as icons, and each tab's and family's icon.

use super::StudioTab;
use crate::domain::text_ops::Family;
use crate::ui::icons::LucideIcon;

/// Every icon key the operators and families use, and its icon.
pub(super) const ICON_KEYS: &[(&str, LucideIcon)] = &[
    ("minimize-2", LucideIcon::Minimize2),
    ("maximize-2", LucideIcon::Maximize2),
    ("activity", LucideIcon::Activity),
    ("languages", LucideIcon::Languages),
    ("user-check", LucideIcon::UserCheck),
    ("clock", LucideIcon::Clock),
    ("arrow-left-right", LucideIcon::ArrowLeftRight),
    ("wand-sparkles", LucideIcon::WandSparkles),
    ("lightbulb", LucideIcon::Lightbulb),
    ("repeat", LucideIcon::Repeat),
    ("rows-3", LucideIcon::Rows3),
    ("list-ordered", LucideIcon::ListOrdered),
    ("circle-x", LucideIcon::CircleX),
    ("book-a", LucideIcon::BookA),
    ("chart-column", LucideIcon::ChartColumn),
    ("shuffle", LucideIcon::Shuffle),
    ("eraser", LucideIcon::Eraser),
    ("heart", LucideIcon::Heart),
    ("book-open-text", LucideIcon::BookOpenText),
    ("venetian-mask", LucideIcon::VenetianMask),
    ("paintbrush", LucideIcon::Paintbrush),
    ("target", LucideIcon::Target),
    ("compass", LucideIcon::Compass),
    ("search", LucideIcon::Search),
    ("pencil-ruler", LucideIcon::PencilRuler),
    ("type", LucideIcon::Type),
    ("sparkles", LucideIcon::Sparkles),
    ("puzzle", LucideIcon::Puzzle),
    ("dices", LucideIcon::Dices),
    ("palette", LucideIcon::Palette),
    ("eye", LucideIcon::Eye),
];

/// The icon of an icon key (a wand for a key this version does not know).
pub fn op_icon(key: &str) -> LucideIcon {
    ICON_KEYS.iter().find(|(name, _)| *name == key).map_or(LucideIcon::WandSparkles, |(_, icon)| *icon)
}

pub fn family_icon(family: Family) -> LucideIcon {
    op_icon(family.icon())
}

pub fn tab_icon(tab: StudioTab) -> LucideIcon {
    match tab {
        StudioTab::Modifiers => LucideIcon::Layers,
        StudioTab::Material => LucideIcon::Palette,
        StudioTab::Lighting => LucideIcon::Sun,
        StudioTab::Camera => LucideIcon::Target,
        StudioTab::World => LucideIcon::Globe,
        StudioTab::Overlays => LucideIcon::Eye,
    }
}
