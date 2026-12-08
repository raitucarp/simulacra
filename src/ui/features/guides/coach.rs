//! [`CoachMark`]: what the "?" marks next to key controls explain, each with an illustration,
//! a title, what it is for and how to try it.

use super::art::GuideArt;
use super::KEY_PREFIX;
use crate::ui::features::data::tr;
use crate::ui::illustration::{EmptyKey, GuideKey, SpotKey};

/// Expands a `Variant => "key", art` table.
macro_rules! coach_marks {
    ($($variant:ident => $key:literal, $art:expr;)*) => {
        /// A control with a "?".
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum CoachMark {
            $($variant,)*
        }

        impl CoachMark {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Stable key: part of the element id and the text keys.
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
        }
    };
}

coach_marks! {
    NewMenu => "new_menu", GuideArt::Guide(GuideKey::Compose);
    FeedTabs => "feed_tabs", GuideArt::Guide(GuideKey::Timeline);
    ThreadViews => "thread_views", GuideArt::Guide(GuideKey::Views);
    Composer => "composer", GuideArt::Guide(GuideKey::Schedule);
    Cadence => "cadence", GuideArt::Guide(GuideKey::Heatmap);
    MiniGraph => "mini_graph", GuideArt::Spot(SpotKey::Connections);
    VaultAdd => "vault_add", GuideArt::Settings("import");
    Facets => "facets", GuideArt::Guide(GuideKey::Filters);
    MoodGrid => "mood_grid", GuideArt::Guide(GuideKey::Mood);
    FocusTimer => "focus_timer", GuideArt::Guide(GuideKey::Timer);
    TimeCapsule => "time_capsule", GuideArt::Empty(EmptyKey::CapsuleSealed);
    Grades => "grades", GuideArt::Guide(GuideKey::Grades);
    LearnPosts => "learn_posts", GuideArt::Spot(SpotKey::Memory);
    InsightTabs => "insight_tabs", GuideArt::Guide(GuideKey::Insights);
    Debate => "debate", GuideArt::Spot(SpotKey::Debate);
    GraphCanvas => "graph_canvas", GuideArt::Empty(EmptyKey::GraphEmpty);
    TaskFilters => "task_filters", GuideArt::Guide(GuideKey::Tasks);
    SearchFilters => "search_filters", GuideArt::Guide(GuideKey::Search);
    AgentTabs => "agent_tabs", GuideArt::Settings("agents");
    ApiKeys => "api_keys", GuideArt::Empty(EmptyKey::CredentialsNone);
    RuleRecipes => "rule_recipes", GuideArt::Guide(GuideKey::Rules); // if-then posts
    RuleSentence => "rule_sentence", GuideArt::Spot(SpotKey::Ideas);
    RuleTry => "rule_try", GuideArt::Spot(SpotKey::RuleRan);
    CanvasShelf => "canvas_shelf", GuideArt::Guide(GuideKey::CanvasShelf); // research canvases
    CanvasConnect => "canvas_connect", GuideArt::Guide(GuideKey::CanvasConnect);
    CanvasArrange => "canvas_arrange", GuideArt::Guide(GuideKey::CanvasArrange);
    StudioStack => "studio_stack", GuideArt::Empty(EmptyKey::StudioEmpty); // the Text studio
    StudioLenses => "studio_lenses", GuideArt::Guide(GuideKey::TextStudio);
    StudioApply => "studio_apply", GuideArt::Guide(GuideKey::TextStudio);
    FrameGallery => "frame_gallery", GuideArt::Empty(EmptyKey::NoFrames); // frames
    FrameBoard => "frame_board", GuideArt::Guide(GuideKey::Frames);
    FrameAsk => "frame_ask", GuideArt::Spot(SpotKey::FrameDone);
}

impl CoachMark {
    /// Text key of one part (`title`, `what`, `how`).
    pub fn text_key(self, part: &str) -> String {
        format!("{KEY_PREFIX}.coach.{}.{part}", self.key())
    }

    fn text(self, part: &str) -> String {
        tr(&self.text_key(part))
    }

    pub fn title(self) -> String {
        self.text("title")
    }

    /// What it is for.
    pub fn what(self) -> String {
        self.text("what")
    }

    /// How to use it.
    pub fn how(self) -> String {
        self.text("how")
    }
}
