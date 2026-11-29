//! Events of the thinking tools: beliefs the user revised, predictions resolved, debates
//! judged, experiments answered, and files brought into the vault.

use super::{Gatherer, Sources};
use crate::domain::beliefs::model::RevisionCause;
use crate::domain::document::record::OriginKind;
use crate::domain::journey::event::EventKind;

pub(super) fn gather(sources: &Sources<'_>, gatherer: &mut Gatherer<'_>) {
    for revision in sources.revisions {
        let changed = revision.old.is_some() && revision.new.is_some() && revision.old != revision.new;
        if changed && revision.cause == RevisionCause::UserEdit {
            gatherer.add(EventKind::Belief, &format!("{}@{}", revision.belief.as_str(), revision.at), revision.at);
        }
    }
    for credence in &sources.credences {
        if let Some(at) = credence.resolved_at {
            gatherer.add(EventKind::Credence, credence.post_id.as_str(), at);
        }
    }
    for debate in sources.debates.iter().filter(|debate| debate.verdict.is_some()) {
        gatherer.add(EventKind::Debate, debate.id.as_str(), debate.updated_at);
    }
    for experiment in sources.experiments.iter().filter(|experiment| !experiment.answers.is_empty()) {
        gatherer.add(EventKind::Experiment, experiment.id.as_str(), experiment.updated_at);
    }
    for document in &sources.documents {
        if matches!(document.record.provenance.origin, OriginKind::File | OriginKind::Url | OriginKind::Import) {
            gatherer.add(EventKind::Import, &document.id, document.created_at);
        }
    }
}
