//! Domain entities and value objects for the Simulacra local social network.

pub mod trait_option;

pub mod activity;
pub mod alchemy; // a node editor for text
pub mod agent_config;
pub mod archetype;
pub mod arena;
pub mod beliefs;
pub mod code; // epic P: runtimes for running code blocks
pub mod canvas; // research canvases
pub mod compose; // T1: free compose text to a tree of drafts
pub mod crypto; // sb X1: password-based seal shared by snapshots and encrypted posts
pub mod data; // sb F2: history, collections and bookmarks, export, snapshots
pub mod document;
pub mod drafts; // U-02: drafts kept in the vault until posted or discarded
pub mod finite_feed; // N4: a daily budget for the feed
pub mod emoji; // R3: emoji names, groups and skin tones
pub mod icons; // epic S: the downloadable icon library
pub mod embedding;
pub mod engine;
pub mod graph;
pub mod insights;
pub mod learning;
pub mod journal;
pub mod journey; // WS4
pub mod image_prompt;
pub mod media;
pub mod ids;
pub mod network;
pub mod packs; // WS5: illustration packs
pub mod palette;
pub mod preferences;
pub mod portrait;
pub mod post;
pub mod post_actions;
pub mod profile;
pub mod reaction; // R: emoji reactions and claps
pub mod rules; // if-then posts
pub mod text_ops; // the Text studio's operators
pub mod publish; // a chain of posts published as one text
pub mod frames; // thinking tools, pieces as posts
pub mod readability; // sb F3
pub mod recommend;
pub mod review;
pub mod search_query; // Q2: search query language
pub mod spend; // sb P16: ask before spending
pub mod symbols; // S1: entry, state, signifiers, custom icons
pub mod thinking;
pub mod thread;
pub mod todo; // D2: to-do tree with spans
pub mod topic;
pub mod traits;
pub mod trash; // U-09: deleted posts and documents, kept for a while
pub mod undo_stack; // U-07: snapshot undo and redo
pub mod views; // epic W: views of a list of posts

pub use agent_config::{
    AgentConfig, AttachmentStyle, CapitalizationStyle, ClassicTemperament, CodeSwitchingStyle,
    CognitiveIntelligenceStyle, CognitivePace, ConflictHandlingStyle, DictionRegister, EmojiUsage,
    EnneagramType, EpistemicStance, GrammarStyle, HumanChronotype, HumanGender, HumorStyle,
    IdentityVariant, InstinctualVariant, LocusOfControl, MbtiType, MentionAttitude,
    MoralFoundation, PostingCadence, PrePostReasoningMode, PromptAssemblyStrategy,
    PunctuationHabit, SentenceLengthPreference,
};
pub use archetype::ArchetypeClass;
pub use document::GroundingDocument;
pub use engine::EngineConfig;
pub use ids::{NetworkId, PostId, ProfileId};
pub use network::Network;
pub use palette::{Palette, PaletteCategory, PaletteScope};
pub use post::{AuthoredPost, Post, MAX_POST_CHARS};
pub use profile::{Profile, ProfileKind, ProfileRole, ANONYMOUS_PROFILE_ID};
pub use thread::{draft_issue, draft_issue_within, first_thread_problem, first_thread_problem_within, split_into_thread, DraftIssue, ThreadProblem};
pub use topic::TrendingTopic;
pub use trait_option::TraitOption;
