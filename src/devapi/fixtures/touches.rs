//! What happened to posts after they were written, through the store's own methods.

use super::failed;
use crate::domain::data::history::SemVer;
use crate::domain::post::garden::Maturity;
use crate::domain::post::properties::{PostProperty, PropertyEdit};
use crate::domain::PostId;
use crate::error::Result;
use crate::state::store::PostEdit;
use crate::state::AppState;
use jiff::Timestamp;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(super) enum Touch {
    Garden { post: PostId, stage: Maturity, at: Timestamp },
    Series {
        post: PostId,
        title: String,
        #[serde(default)]
        goal: Option<u32>,
    },
    Question { post: PostId },
    /// Ticks the `index`-th to-do.
    Tick { post: PostId, index: usize, at: Timestamp },
    Edit { post: PostId, text: String, note: String, at: Timestamp },
    /// Immutable posts: an agent rethinks its own post as a new version.
    Revise { post: PostId, text: String, note: String, at: Timestamp },
    /// Immutable posts: keeps every version of the post from now on.
    Lock { post: PostId },
    /// Retracts the post (a new version when it is locked).
    Retract { post: PostId, reason: String, at: Timestamp },
    /// Post properties: gives `post` the property `key` → `value` (an annotation on an agent's post).
    Property {
        post: PostId,
        key: String,
        value: PostId,
        #[serde(default)]
        pin: bool,
        at: Timestamp,
    },
}

impl Touch {
    pub fn apply(self, state: &mut AppState, now: Timestamp) -> Result<()> {
        let at = match &self {
            Self::Garden { at, .. } | Self::Tick { at, .. } | Self::Edit { at, .. } | Self::Revise { at, .. } | Self::Retract { at, .. } | Self::Property { at, .. } => *at,
            Self::Series { .. } | Self::Question { .. } | Self::Lock { .. } => now,
        };
        crate::time::with_now(at, || match self {
            Self::Garden { post, stage, at } => state.set_garden(&post, Some(stage), at).map(|_| ()),
            Self::Series { post, title, goal } => state.add_to_series(&post, &title, goal).map(|_| ()),
            Self::Question { post } => state.set_question(&post, true),
            Self::Tick { post, index, .. } => state.toggle_todo(&post, index).map(|_| ()),
            Self::Edit { post, text, note, at } => {
                let edit = PostEdit { note, ..PostEdit::text(text) };
                let revision = state.edit_post_version(&post, &edit, at)?;
                revision.map(|_| ()).ok_or_else(|| failed(format!("the edit of {} changes nothing", post.as_str())))
            }
            Self::Revise { post, text, note, at } => state.agent_revise_post(&post, &text, &note, at)?.map(|_| ()).ok_or_else(|| failed(format!("the revision of {} changes nothing", post.as_str()))),
            Self::Lock { post } => state.set_post_immutable(&post, true).map(|_| ()),
            Self::Retract { post, reason, at } => state.mark_correction(&post, crate::domain::post::correction::CorrectionKind::Retracted, &reason, at).map(|_| ()),
            Self::Property { post, key, value, pin, at } => {
                let property = PostProperty::new(&key, value);
                let property = if pin { property.pinned(SemVer::ORIGINAL) } else { property };
                state.edit_properties(&post, &PropertyEdit::Add(property), at).map(|_| ()).map_err(|problem| failed(format!("the property {key} of {}: {}", post.as_str(), problem.key())))
            }
        })
    }
}
