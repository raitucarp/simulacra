use super::{at, day};
use crate::domain::beliefs::{BeliefId, BeliefSource, Credence as Belief, Revision, RevisionCause};
use crate::domain::document::record::OriginKind;
use crate::domain::journal::{FocusSession, JournalBook, JournalEntry, RecordId};
use crate::domain::journey::history::{new_events, Known, Sources};
use crate::domain::journey::{EventKind, JourneyEvent, JourneyProfile};
use crate::domain::post::garden::{GardenNote, Maturity};
use crate::domain::post::open_question::Answered;
use crate::domain::post::PostOrigin;
use crate::domain::review::{Grade, ItemId, Phase, ReviewEntry, ReviewMode};
use crate::domain::thinking::credence::{Credence, Outcome};
use crate::domain::{GroundingDocument, NetworkId, Post, PostId, Profile, ProfileId};

fn post(id: &str, offset: i64) -> Post {
    let mut post = Post::create(id, "net", Profile::new_primary("u", "User", "@user"), "a thought").expect("a post");
    post.created_at = at(offset, 0);
    post
}

fn answer(item: &str, offset: i64, minute: i64, phase_before: Phase, grade: Grade) -> ReviewEntry {
    ReviewEntry {
        item_id: ItemId::new(item),
        network_id: NetworkId::new("net"),
        reviewed_at: at(offset, minute),
        day: day(offset),
        grade,
        mode: ReviewMode::Review,
        confidence: None,
        correct: None,
        phase_before,
        interval: 1,
        stability: 1.0,
        difficulty: 1.0,
        retrievability: None,
    }
}

/// Everything a vault may hold.
#[derive(Default)]
struct Vault {
    posts: Vec<Post>,
    documents: Vec<GroundingDocument>,
    reviews: Vec<ReviewEntry>,
    journal: JournalBook,
    revisions: Vec<Revision>,
    credences: Vec<Credence>,
}

impl Vault {
    fn events(&self, known: &Known, profile: &JourneyProfile) -> Vec<JourneyEvent> {
        let sources = Sources {
            posts: self.posts.iter().collect(),
            documents: self.documents.iter().collect(),
            reviews: &self.reviews,
            journal: &self.journal,
            revisions: &self.revisions,
            credences: self.credences.iter().collect(),
            debates: &[],
            experiments: &[],
            goals: &[],
            cycles: &[],
        };
        new_events(&sources, known, profile, at(100, 0))
    }

    /// `(kind, source)` of everything, sorted.
    fn keys(&self) -> Vec<(&'static str, String)> {
        let mut keys: Vec<_> = self.events(&Known::default(), &JourneyProfile::default()).into_iter().map(|e| (e.kind.key(), e.source)).collect();
        keys.sort();
        keys
    }
}

fn pair(kind: &'static str, source: &str) -> (&'static str, String) {
    (kind, source.to_string())
}

#[test]
fn posts_and_replies_count_and_reposts_imports_and_feelings_do_not() {
    let reply = Post { reply_to_id: Some(PostId::new("p")), ..post("r", 0) };
    let repost = Post { repost_id: Some(PostId::new("p")), content: String::new(), ..post("again", 0) };
    let mut imported = post("chapter", 0);
    imported.extras.origin = Some(PostOrigin::Import);
    let mut captured = post("note", 0);
    captured.extras.origin = Some(PostOrigin::Capture);
    let vault = Vault { posts: vec![post("p", 0), reply, repost, imported, captured], ..Vault::default() };
    assert_eq!(vault.keys(), [pair("post", "note"), pair("post", "p"), pair("reply", "r")]);
}

#[test]
fn garden_stages_and_answers_are_read_from_posts() {
    let mut note = post("n", 0);
    note.extras.garden = Some(GardenNote { maturity: Maturity::Evergreen, planted_at: at(0, 0), tended_at: Some(at(5, 0)) });
    let mut question = post("q", 0);
    question.extras.answered = Some(Box::new(Answered { at: at(2, 0), answer: None }));
    let vault = Vault { posts: vec![note, question], ..Vault::default() };
    assert_eq!(vault.keys(), [pair("answer", "q"), pair("garden", "n:budding"), pair("garden", "n:evergreen"), pair("post", "n"), pair("post", "q")]);
    let events = vault.events(&Known::default(), &JourneyProfile::default());
    let grown: Vec<u32> = events.iter().filter(|e| e.kind == EventKind::Garden).map(|e| e.amount).collect();
    assert_eq!(grown, [1, 2]);
}

#[test]
fn answers_close_together_are_one_session_and_first_recalls_graduate() {
    let reviews = vec![
        answer("a", 0, 0, Phase::New, Grade::Good),
        answer("b", 0, 10, Phase::New, Grade::Good),
        answer("a", 0, 90, Phase::Review, Grade::Again),
        answer("a", 3, 0, Phase::Review, Grade::Good),
        answer("a", 9, 0, Phase::Review, Grade::Good),
    ];
    let vault = Vault { reviews, ..Vault::default() };
    let events = vault.events(&Known::default(), &JourneyProfile::default());
    let count = |kind| events.iter().filter(|e| e.kind == kind).count();
    assert_eq!((count(EventKind::Review), count(EventKind::Card)), (4, 1));
    assert_eq!(events.iter().find(|e| e.kind == EventKind::Card).map(|e| e.day), Some(day(3)), "forgetting is not graduating");
}

#[test]
fn the_journal_gives_days_and_minutes_and_no_text() {
    let entry = JournalEntry::new(RecordId::new("e"), day(0), at(0, 0), "my secret");
    let blank = JournalEntry::new(RecordId::new("blank"), day(0), at(0, 0), "  ");
    let session = FocusSession {
        id: RecordId::new("s"), day: day(1), started_at: at(1, 0), ended_at: at(1, 50), intention: "my plan".into(), planned_minutes: 50, focused_minutes: 48,
        link: None, distractions: 0, outcome: None, reflection: String::new(),
    };
    let vault = Vault { journal: JournalBook { entries: vec![entry, blank], sessions: vec![session], ..JournalBook::default() }, ..Vault::default() };
    assert_eq!(vault.keys(), [pair("focus", "s"), pair("journal", "e")]);
    let events = vault.events(&Known::default(), &JourneyProfile::default());
    assert_eq!(events.iter().map(|e| (e.day, e.amount)).collect::<Vec<_>>(), [(day(0), 1), (day(1), 48)]);
    assert!(!format!("{events:?}").contains("secret") && !format!("{events:?}").contains("plan"));
}

#[test]
fn only_the_users_own_belief_edits_and_resolved_predictions_count() {
    let revision = |cause, old: Option<i32>, offset| Revision {
        belief: BeliefId::new("b"), agent: ProfileId::new("ada"), proposition: "p".into(), old: old.map(Belief::from_percent), new: Some(Belief::from_percent(80)),
        cause, reason: String::new(), source: BeliefSource::user(), at: at(offset, 0),
    };
    let revisions = vec![revision(RevisionCause::UserEdit, Some(20), 0), revision(RevisionCause::UserEdit, None, 1), revision(RevisionCause::UserEdit, Some(80), 2), revision(RevisionCause::Evidence, Some(20), 3)];
    let open = Credence::new(PostId::new("open"), 60, at(0, 0));
    let resolved = Credence::new(PostId::new("done"), 60, at(0, 0)).resolved(Outcome::True, "", at(4, 0));
    let vault = Vault { revisions, credences: vec![open, resolved], ..Vault::default() };
    let kinds: Vec<&str> = vault.keys().iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds, ["belief", "credence"]);
}

#[test]
fn imported_files_count_and_typed_or_seeded_ones_do_not() {
    let document = |id: &str, origin| {
        let mut document = GroundingDocument::new(id, "net", id, "text");
        document.record.provenance.origin = origin;
        document
    };
    let documents = [("file", OriginKind::File), ("url", OriginKind::Url), ("book", OriginKind::Import), ("typed", OriginKind::Typed), ("seed", OriginKind::Seed)];
    let vault = Vault { documents: documents.into_iter().map(|(id, origin)| document(id, origin)).collect(), ..Vault::default() };
    assert_eq!(vault.keys(), [pair("import", "book"), pair("import", "file"), pair("import", "url")]);
}

#[test]
fn reading_twice_adds_nothing_and_a_deleted_source_keeps_its_event() {
    let mut vault = Vault { posts: vec![post("a", 0), post("b", 1)], ..Vault::default() };
    let first = vault.events(&Known::default(), &JourneyProfile::default());
    assert_eq!(first.len(), 2);
    assert!(first.windows(2).all(|pair| pair[0].at <= pair[1].at), "oldest first");
    let known = Known::of(&first);
    assert!(vault.events(&known, &JourneyProfile::default()).is_empty());
    vault.posts.remove(0);
    vault.posts.push(post("c", 2));
    let next = vault.events(&known, &JourneyProfile::default());
    assert_eq!(next.iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ["c"]);
    assert!(known.contains(EventKind::Post, "a"));
}

#[test]
fn a_reset_is_never_read_back_past() {
    let vault = Vault { posts: vec![post("before", 0), post("after", 10)], ..Vault::default() };
    let events = vault.events(&Known::default(), &JourneyProfile::reset(at(5, 0)));
    assert_eq!(events.iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ["after"]);
}

#[test]
fn a_time_still_to_come_counts_as_now() {
    let vault = Vault { posts: vec![post("future", 400)], ..Vault::default() };
    assert_eq!(vault.events(&Known::default(), &JourneyProfile::default())[0].at, at(100, 0));
}
