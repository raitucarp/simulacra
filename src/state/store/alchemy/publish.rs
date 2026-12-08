//! After an output's posts are written: an output aimed at a publication adds them to its end.

use super::super::AppState;
use crate::domain::alchemy::{OutputAction, Writing};
use crate::domain::PostId;
use crate::error::Result;

impl AppState {
    /// Adds the posts `written` for `writing` to the publication it names: the publication and
    /// how many posts were new to it, or `None` when the output goes elsewhere.
    pub fn publish_alchemy(&mut self, writing: &Writing, written: &[PostId]) -> Result<Option<(PostId, usize)>> {
        let OutputAction::Publication(publication) = &writing.action else { return Ok(None) };
        let added = self.add_to_publication(publication, written.to_vec())?;
        Ok(Some((publication.clone(), added)))
    }
}
