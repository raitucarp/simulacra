//! Typed keys of the non-trait illustration families, one variant per asset file, plus the
//! canvas size of every illustration kind (see `assets/illustrations/STYLE.md`).

/// Root of every illustration asset path.
pub const ILLUSTRATION_ROOT: &str = "illustrations";
/// File extension of illustration templates.
pub const ILLUSTRATION_EXT: &str = "svg";

/// Illustration family, which fixes the template canvas (viewBox) size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IllustrationKind {
    TraitCard,
    Step,
    Class,
    Guide,
    Empty,
    Portrait,
    /// A post symbol (S3).
    Symbol,
    /// A Journey badge, trophy, emblem, tree, flower or roof (WS4).
    Journey,
}

impl IllustrationKind {
    /// The family of the illustration key `key` (`empty/no_posts`), from its folder.
    pub fn of_key(key: &str) -> Self {
        match key.split('/').next().unwrap_or_default() {
            "journey" if key.starts_with("journey/scenes/") => Self::Step,
            "journey" if key.starts_with("journey/pomodoro/") => Self::Empty,
            "journey" => Self::Journey,
            "steps" | "vault" => Self::Step,
            "classes" | "palettes" => Self::Class,
            "guide" => Self::Guide,
            "empty" | "workspaces" => Self::Empty,
            "portrait" | "forms" => Self::Portrait,
            "symbols" | "garden" => Self::Symbol,
            _ => Self::TraitCard,
        }
    }

    /// Template canvas (viewBox width, height) in SVG units.
    pub const fn canvas(self) -> (f32, f32) {
        match self {
            Self::TraitCard => (160.0, 120.0),
            Self::Step => (320.0, 120.0),
            Self::Class => (200.0, 240.0),
            Self::Guide => (128.0, 128.0),
            Self::Empty => (240.0, 160.0),
            Self::Portrait => (256.0, 256.0),
            Self::Symbol => (64.0, 64.0),
            Self::Journey => (128.0, 128.0),
        }
    }
}

/// Generates a key enum with `ALL`, `KIND`, `key()` and `path()` for one asset folder.
macro_rules! art_keys {
    ($(#[$meta:meta])* $name:ident in $dir:literal as $kind:ident { $($variant:ident => $key:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            /// Every key, one per asset file.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];
            /// Illustration family (canvas size) of these assets.
            pub const KIND: IllustrationKind = IllustrationKind::$kind;

            /// Asset file stem.
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)+
                }
            }

            /// Asset path: `illustrations/<dir>/<key>.svg`.
            pub fn path(self) -> String {
                format!("{ILLUSTRATION_ROOT}/{}/{}.{ILLUSTRATION_EXT}", $dir, self.key())
            }
        }
    };
}

art_keys! {
    /// Banner of one Agent Forge step.
    StepKey in "steps" as Step {
        Origin => "origin", Appearance => "appearance", Attributes => "attributes",
        Birthsign => "birthsign", Mind => "mind", Disposition => "disposition", Voice => "voice",
        Relationships => "relationships", DailyLife => "daily_life", Grimoire => "grimoire",
        Review => "review",
        Embodiment => "embodiment", Rhetoric => "rhetoric", Engine => "engine",
    }
}

art_keys! {
    /// Full-height art of an archetype class.
    ClassKey in "classes" as Class {
        SocraticGadfly => "socratic_gadfly", StoicSage => "stoic_sage",
        EmpiricalScientist => "empirical_scientist", ExistentialPoet => "existential_poet",
        RationalistArchitect => "rationalist_architect", MysticVisionary => "mystic_visionary",
        CompassionateMentor => "compassionate_mentor", ContrarianTrickster => "contrarian_trickster",
    }
}

art_keys! {
    /// Pose of the guide owl.
    GuidePose in "guide" as Guide {
        Idle => "idle", Point => "point", Think => "think", Read => "read", Cheer => "cheer",
    }
}

art_keys! {
    /// Empty-state scene.
    EmptyKey in "empty" as Empty {
        NoPosts => "no_posts", NoAgents => "no_agents", NoDocuments => "no_documents",
        NoNetwork => "no_network", NoResults => "no_results", GraphEmpty => "graph_empty",
        VaultEmpty => "vault_empty", VaultNoMatches => "vault_no_matches",
        ReviewEmpty => "review_empty", ReviewDone => "review_done",
        // sb D3
        InspectorIdle => "inspector_idle", ActionsIdle => "actions_idle", ImageIdeas => "image_ideas",
        ImageResults => "image_results", ImportNothing => "import_nothing", CredentialsNone => "credentials_none",
        SubjectsNone => "subjects_none",
        // sb E3
        JournalEmpty => "journal_empty", MoodEmpty => "mood_empty", FocusEmpty => "focus_empty", CapsulesEmpty => "capsules_empty",
        CapsuleSealed => "capsule_sealed",
        NoRules => "no_rules", NoRuleRuns => "no_rule_runs", // if-then posts
        StudioEmpty => "studio_empty", NoPublications => "no_publications", ChainEmpty => "chain_empty", NoFrames => "no_frames", NoProperties => "no_properties", NoPropertyBacklinks => "no_property_backlinks", NoPropertyTable => "no_property_table", AlchemyEmpty => "alchemy_empty", CanvasEmpty => "canvas_empty", NoVersions => "no_versions", FramesEmpty => "frames_empty", // the Text studio; publications; frames (and the Frames screen); post properties; alchemy: the empty bench; research canvases; immutable posts
    }
}

art_keys! {
    /// Small reusable spot scene (sb D3).
    SpotKey in "spot" as TraitCard {
        Ideas => "ideas", Connections => "connections", Memory => "memory", Reading => "reading",
        Writing => "writing", Debate => "debate", Calm => "calm",
        Journal => "journal", // sb E3: the Journal page header
        Atlas => "atlas", // WS4: the Journey page header
        RuleRan => "rule_ran", // if-then posts: a rule ran
        FrameDone => "frame_done", AlchemyWritten => "alchemy_written", // frames: a piece became a post; alchemy: a graph wrote posts
    }
}

art_keys! {
    /// Art beside a notice: a missing key, offline, a failure, work in progress (sb D3).
    NoticeKey in "notice" as TraitCard {
        NoKey => "no_key", Offline => "offline", Error => "error", Working => "working",
    }
}
