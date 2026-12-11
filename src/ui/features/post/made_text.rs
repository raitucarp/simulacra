//! U-15, U-17: the words for what AI had a hand in a post: the chip on a post of the user's that
//! carries AI-written text, and the lines of "Behind this post".

use crate::domain::post::{AiAsk, MadeWithAi};
use crate::domain::{Post, Profile, ProfileId};
use rust_i18n::t;

/// Finds a profile's name by id (`None`: not known any more).
pub type NameOf<'a> = &'a dyn Fn(&ProfileId) -> Option<String>;

/// The agent named on `made`, by name.
fn agent_name(made: &MadeWithAi, name_of: NameOf<'_>) -> Option<String> {
    made.agent.as_ref().and_then(name_of)
}

/// The chip on `post` by `author`: how AI made the text of a post of the user's, or that an
/// Alchemy graph wrote it. `None` on an agent's own post (its author badge already says AI)
/// and on posts AI had no hand in.
pub fn made_chip_text(post: &Post, author: &Profile, name_of: NameOf<'_>) -> Option<String> {
    if author.is_agent() {
        return None;
    }
    let Some(made) = post.extras.made.as_deref() else {
        let written = post.extras.alchemy.as_ref().is_some_and(|mark| mark.key.is_empty());
        return written.then(|| t!("provenance.chip.alchemy").to_string());
    };
    let name = agent_name(made, name_of);
    let model = made.model.as_ref().map(|model| model.label());
    Some(match (&made.asked, name, model) {
        (AiAsk::Alchemy, Some(name), _) => t!("provenance.chip.alchemy_agent", name = name),
        (AiAsk::Alchemy, None, _) => t!("provenance.chip.alchemy_ai"),
        (AiAsk::Verdict, _, Some(model)) => t!("provenance.chip.verdict_model", model = model),
        (AiAsk::Verdict, _, None) => t!("provenance.chip.verdict"),
        (AiAsk::Summary, ..) => t!("provenance.chip.summary"),
        (AiAsk::Studio, Some(name), _) => t!("provenance.chip.studio_agent", name = name),
        (AiAsk::Studio, None, _) => t!("provenance.chip.studio"),
        _ => t!("provenance.chip.other"),
    }
    .to_string())
}

/// What the AI was asked to do, as a line of "Behind this post".
pub fn asked_text(asked: &AiAsk) -> String {
    match asked {
        AiAsk::NewPost { topic, .. } if !topic.trim().is_empty() => t!("provenance.asked.new_post_topic", topic = topic.trim()).to_string(),
        AiAsk::Progress { item } => t!("provenance.asked.progress", item = item.trim()).to_string(),
        other => {
            let key = format!("provenance.asked.{}", other.key());
            t!(key.as_str()).to_string()
        }
    }
}

/// Who wrote the text: the agent who wrote the post, or the one named on its record.
pub fn writer_text(post: &Post, author: &Profile, name_of: NameOf<'_>) -> Option<String> {
    let name = if author.is_agent() { Some(author.name.clone()) } else { post.extras.made.as_deref().and_then(|made| agent_name(made, name_of)) };
    name.map(|name| t!("provenance.agent", name = name).to_string())
}

/// Where the post lives and where its text was sent to be written.
pub fn where_text(made: Option<&MadeWithAi>) -> String {
    match made.and_then(|made| made.model.as_ref()).map(|model| model.provider.trim().to_string()).filter(|provider| !provider.is_empty()) {
        Some(provider) => t!("provenance.where_sent", provider = provider).to_string(),
        None => t!("provenance.where_unknown").to_string(),
    }
}

/// The model line: provider and model, or that it was not recorded.
pub fn model_text(made: Option<&MadeWithAi>) -> String {
    made.and_then(|made| made.model.as_ref()).map(|model| model.label()).filter(|label| !label.is_empty()).unwrap_or_else(|| t!("provenance.model_unknown").to_string())
}
