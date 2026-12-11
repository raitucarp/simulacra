//! N3, N6–N10: what a post's "…" menu offers beyond its data, read from the post (and the
//! store) by the feed for every card, and the lists every menu shares.

use crate::domain::post::audience::Audience;
use crate::domain::post::garden::Maturity;
use crate::domain::post::pinned::QuoteDrift;
use crate::domain::{Post, PostId, ProfileId};
use crate::state::AppState;

/// The facts of one post its menu needs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostFacts {
    /// Its garden stage, once planted (N3).
    pub garden: Option<Maturity>,
    /// Its pinned quote's source changed but still holds the words: it can be re-pinned (N7).
    pub repinnable: bool,
    /// Who may read it (`None`: everyone, N8).
    pub audience: Option<Audience>,
    /// It was asked of the room already (N9).
    pub asked: bool,
    /// The title of the series it is part of (N10).
    pub series: Option<String>,
    /// Its voice note can be transcribed: it has none yet, and the post is not locked (N11).
    pub transcribable: bool,
    /// It was retracted or corrected (N14).
    pub correction: Option<crate::domain::post::correction::CorrectionKind>,
    /// The term it defines (N17).
    pub defines: Option<String>,
    /// Where it stands as a question, and whether it is a feeling (N18).
    pub question: Option<crate::domain::post::open_question::QuestionState>,
    pub feeling: bool,
    /// The user's open question it replies to (N18: it may answer it).
    pub answers: Option<PostId>,
    /// It is marked as having changed the user's mind (N19).
    pub changed_mind: bool,
    /// It keeps a translation (N20).
    pub translation: bool,
    /// If-then posts: the rules that watch it.
    pub rules: Vec<WatchingRule>,
    /// Frames: the post is a frame, or a piece of one.
    pub frame: Option<crate::ui::features::frames::post_menu::FrameFacts>,
    /// U-17: an agent wrote it and can be asked again for the same thing.
    pub ask_again: bool,
}

impl PostFacts {
    /// The facts of `post` in `state`.
    pub fn of(post: &Post, state: &AppState) -> Self {
        Self {
            garden: post.extras.garden.map(|note| note.maturity),
            repinnable: state.quote_drift(post) == Some(QuoteDrift::SourceChanged),
            audience: post.extras.audience.as_deref().cloned(),
            asked: post.extras.question.is_some(),
            series: post.extras.series.as_ref().map(|entry| entry.title.clone()),
            transcribable: !post.is_locked() && post.extras.voice.as_ref().is_some_and(|voice| voice.transcript.is_none()),
            correction: post.extras.correction.as_ref().map(|c| c.kind),
            defines: post.extras.defines.as_ref().map(|definition| definition.term.clone()),
            question: crate::domain::post::open_question::question_state(post),
            feeling: post.kind.is_feeling(),
            changed_mind: post.extras.mind_change.is_some(),
            translation: !post.is_locked() && post.extras.translation.is_some(),
            frame: crate::ui::features::frames::post_menu::frame_facts(post, state),
            ask_again: state.author_of(post).is_agent() && crate::domain::post::repeat_ask(post).is_some(),
            rules: state.rules.watching(&post.id).map(WatchingRule::of).collect(),
            answers: post.reply_to_id.as_ref().and_then(|parent| state.get_post(parent)).filter(|parent| !parent.is_locked() && crate::domain::post::open_question::is_open(parent) && state.author_of(parent).is_human_persona()).map(|parent| parent.id.clone()),
        }
    }
}

/// What every card's menu shares, gathered once per render.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdeaSource {
    /// The active network's agents, by name: who a post can be shared with (N8).
    pub agents: Vec<(ProfileId, String)>,
    /// The titles of the active network's series, most recently added to first (N10).
    pub series: Vec<String>,
    /// N11: the post whose voice note is playing in the app.
    pub playing: Option<PostId>,
    /// N11: the post whose voice note is being transcribed.
    pub transcribing: Option<PostId>,
    /// N13: the claim the AI is asked about, and its answers by post.
    pub rechecking: Option<PostId>,
    pub rechecks: Vec<(PostId, String)>,
    /// N17: the defined terms, read on hover in every body.
    pub glossary: std::rc::Rc<crate::domain::post::glossary::Glossary>,
    /// N20: the posts shown in the language the user is learning, the one being translated,
    /// and that language's native name.
    pub translated: Vec<PostId>,
    pub translating: Option<PostId>,
    pub study_language: String,
    /// Research canvases: the network's newest canvases (id, name), for "Place on canvas ▸".
    pub canvases: Vec<(PostId, String)>,
    /// Post properties: the recent keys and the open backlink groups.
    pub properties: crate::ui::features::properties::PropertySource,
    /// Publications: the network's latest ones (id, title), offered to add a post to.
    pub publications: Vec<(PostId, String)>,
    /// Frames: the frame opened last this session (its tool and question), for "Add to".
    pub last_frame: Option<(PostId, crate::domain::frames::ToolKey, String)>,
}

/// If-then posts: a rule that watches a post, by id with its sentence, and whether it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchingRule {
    pub id: PostId,
    pub words: String,
    pub enabled: bool,
}

impl WatchingRule {
    fn of(rule: &Post) -> Self {
        Self { id: rule.id.clone(), words: crate::domain::rules::title_of(&rule.content), enabled: rule.kind.rule().is_some_and(|spec| spec.enabled) }
    }
}
