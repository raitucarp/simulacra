//! Provenance and labelling (U-15, U-17): the "made with AI" chip under a post, the inspector's
//! "Behind this post" card and its Ask again button; see the parent module for the rules.

/// The chip under a post of the user's that carries AI text: `post-made-with:<post>`.
pub const POST_MADE_WITH: &str = "post-made-with";
/// The inspector's "Behind this post" card, and its "Ask <agent> again" button.
pub const BEHIND_POST: &str = "behind-post";
pub const BEHIND_ASK_AGAIN: &str = "behind-post-ask-again";
