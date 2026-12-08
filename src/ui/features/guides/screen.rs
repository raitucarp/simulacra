//! [`GuideScreen`]: the main screens, each with its "How this works" guide: an illustration
//! and two to four points, every point beside the icon of the control it is about.

use super::art::GuideArt;
use super::KEY_PREFIX;
use crate::state::NavigationTab;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::icons::LucideIcon as I;
use crate::ui::illustration::{GuideKey, SpotKey};

/// Expands a `Variant => "key", art, [icons]` table.
macro_rules! guide_screens {
    ($($variant:ident => $key:literal, $art:expr, $icons:expr;)*) => {
        /// A screen with a guide.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum GuideScreen {
            $($variant,)*
        }

        impl GuideScreen {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Stable key: persisted when dismissed, and part of the text keys.
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)*
                }
            }

            pub const fn art(self) -> GuideArt {
                match self {
                    $(Self::$variant => $art,)*
                }
            }

            /// The icon of each point, in order.
            pub const fn icons(self) -> &'static [LucideIcon] {
                match self {
                    $(Self::$variant => &$icons,)*
                }
            }
        }
    };
}

guide_screens! {
    Timeline => "timeline", GuideArt::Guide(GuideKey::Timeline), [I::Plus, I::MessageSquare, I::Users];
    Vault => "vault", GuideArt::Spot(SpotKey::Reading), [I::FileUp, I::BookOpen, I::Filter];
    Saved => "saved", GuideArt::Guide(GuideKey::Saved), [I::Bookmark, I::Folder];
    Journal => "journal", GuideArt::Spot(SpotKey::Journal), [I::Lock, I::HeartPulse, I::Timer, I::Mail];
    Review => "review", GuideArt::Spot(SpotKey::Memory), [I::GraduationCap, I::Eye, I::Calendar];
    Journey => "journey", GuideArt::Spot(SpotKey::Atlas), [I::Compass, I::Waypoints, I::Sprout, I::Lock];
    Arena => "arena", GuideArt::Spot(SpotKey::Debate), [I::Swords, I::FlaskConical, I::Cpu];
    Agents => "agents", GuideArt::Settings("agents"), [I::UserPlus, I::Users, I::Zap];
    Personas => "personas", GuideArt::Spot(SpotKey::Ideas), [I::UserCheck, I::Repeat, I::UserPlus];
    Forge => "forge", GuideArt::Guide(GuideKey::Forge), [I::Dices, I::ListOrdered, I::Sparkles];
    Insights => "insights", GuideArt::Guide(GuideKey::Insights), [I::ChartColumn, I::Eye, I::Filter];
    Tasks => "tasks", GuideArt::Guide(GuideKey::Tasks), [I::ListChecks, I::Calendar, I::Check];
    MindGraph => "mind_graph", GuideArt::Spot(SpotKey::Connections), [I::Share2, I::Maximize2, I::ExternalLink];
    Search => "search", GuideArt::Guide(GuideKey::Search), [I::Search, I::Filter, I::Bookmark];
    Rules => "rules", GuideArt::Guide(GuideKey::Rules), [I::Zap, I::Sparkles, I::Undo2]; // if-then posts
    Canvas => "canvas", GuideArt::Guide(GuideKey::Canvas), [I::PanelLeft, I::Waypoints, I::LayoutGrid]; // research canvases
    TextStudio => "text_studio", GuideArt::Guide(GuideKey::TextStudio), [I::Layers, I::Sun, I::Check]; // the Text studio
    Workspaces => "workspaces", GuideArt::Guide(GuideKey::Workspaces), [I::LayoutGrid, I::Pencil, I::Plus]; // the title bar's workspaces
    Publish => "publish", GuideArt::Guide(GuideKey::Publish), [I::Library, I::ListOrdered, I::Rocket]; // publications
    Versions => "versions", GuideArt::Guide(GuideKey::Versions), [I::Lock, I::GitCompareArrows, I::GitBranch]; // immutable posts
    Frames => "frames", GuideArt::Guide(GuideKey::Frames), [I::LayoutGrid, I::PenLine, I::Sparkles]; // frames
    Alchemy => "alchemy", GuideArt::Guide(GuideKey::Alchemy), [I::FlaskConical, I::Spline, I::Sparkles]; // alchemy
    Settings => "settings", GuideArt::Settings("general"), [I::Search, I::Check, I::RotateCcw];
}

impl GuideScreen {
    /// The screen with `key`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|screen| screen.key() == key)
    }

    /// The guide of a place in the center column, when it has one. (Appearance opens the
    /// settings; a place added later has no guide until it is listed here.)
    pub fn of_tab(tab: NavigationTab) -> Option<Self> {
        Some(match tab {
            NavigationTab::Timeline => Self::Timeline,
            NavigationTab::Knowledge => Self::Vault,
            NavigationTab::AgentLab => Self::Agents,
            NavigationTab::PersonaLab => Self::Personas,
            NavigationTab::MindGraph => Self::MindGraph,
            NavigationTab::Review => Self::Review,
            NavigationTab::Insights => Self::Insights,
            NavigationTab::Journal => Self::Journal,
            NavigationTab::Journey => Self::Journey,
            NavigationTab::Arena => Self::Arena,
            NavigationTab::Tasks => Self::Tasks,
            NavigationTab::Search => Self::Search,
            NavigationTab::Rules => Self::Rules,
            NavigationTab::Alchemy => Self::Alchemy,
            NavigationTab::Publications => Self::Publish, NavigationTab::TextStudio => Self::TextStudio, NavigationTab::Canvas => Self::Canvas,
            NavigationTab::Versions => Self::Versions, NavigationTab::Frames => Self::Frames,
            _ => return None,
        })
    }

    /// Text key of one part (`title`, `p1`…).
    pub fn text_key(self, part: &str) -> String {
        format!("{KEY_PREFIX}.screen.{}.{part}", self.key())
    }

    /// Translated title.
    pub fn title(self) -> String {
        tr(&self.text_key("title"))
    }

    /// Translated points with their icons, in order.
    pub fn points(self) -> Vec<(LucideIcon, String)> {
        let text = |index: usize| tr(&self.text_key(&format!("p{}", index + 1)));
        self.icons().iter().enumerate().map(|(index, icon)| (*icon, text(index))).collect()
    }
}
