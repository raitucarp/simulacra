//! Pasting a post onto a canvas: the post a pasted link (`simulacra://<network>/post/<id>`)
//! or bare post id names.

use crate::domain::post::distill::PERMALINK_SCHEME;
use crate::domain::PostId;

const POST_SEGMENT: &str = "/post/";
const ID_PREFIX: &str = "post_";

/// The post `text` links to, if it is a post link or a post id.
pub fn linked_post(text: &str) -> Option<PostId> {
    let text = text.trim();
    let id = match text.strip_prefix(PERMALINK_SCHEME) {
        Some(rest) => rest.split_once(POST_SEGMENT)?.1,
        None if text.starts_with(ID_PREFIX) => text,
        None => return None,
    };
    let id = id.split(|c: char| c.is_whitespace() || c == ')' || c == '/' || c == '?').next()?;
    (!id.is_empty()).then(|| PostId::new(id))
}
