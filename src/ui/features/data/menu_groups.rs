//! The post's data entries, sorted into the sections of the post menu (M1): what answers it,
//! what studies it, what keeps and sorts it, how it is seen and shared, how it changed, and
//! what ends it. The post menu places each group; every entry keeps the condition it had.

use super::events::DataEvent;
use super::post_menu::{collections_submenu, item, DataControls};
use super::question::QuestionEvent;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuEntry, MenuItem, MenuText, Submenu};

/// Every data entry of one post, by the section it belongs to.
#[derive(Default)]
pub struct DataMenu {
    /// Respond: "Reply in the margin…".
    pub respond: Vec<MenuItem>,
    /// Think with AI: "Fork a what-if…".
    pub think: Vec<MenuItem>,
    /// Think: the families of thinking tools (frames), none on a locked post; then "Place on canvas ▸".
    pub frames: Vec<Submenu>,
    /// Study: words to review; the post as a question; its terms.
    pub review: Vec<MenuItem>,
    pub questions: Vec<MenuItem>,
    pub terms: Vec<MenuItem>,
    /// Organize: keeping and sorting it; its lifecycle; deleting it on a timer (destructive).
    pub keep: Vec<MenuEntry>,
    pub lifecycle: Vec<MenuEntry>,
    pub expiry: Option<Submenu>,
    /// View: translation, lens fan, transcript.
    pub view: Vec<MenuItem>,
    /// Share & copy: who can read it; adding it to a publication.
    pub audience: Option<Submenu>,
    pub publish: Option<Submenu>,
    /// Edit & history: edit, versions, the lock, corrections, change of mind; retracting (destructive).
    pub edit: Vec<MenuEntry>,
    pub retract: Option<MenuItem>,
}

fn bookmark_item(controls: &DataControls) -> MenuItem {
    let (id, key, icon) = if controls.bookmarked { (ids::UNBOOKMARK, "data.menu.unbookmark", LucideIcon::BookmarkCheck) } else { (ids::BOOKMARK, "data.menu.bookmark", LucideIcon::Bookmark) };
    item(id, MenuText::key(key), icon, DataEvent::ToggleBookmark(controls.post_id.clone()), &controls.on_event)
}

/// Edit (the user's own), Versions › once the post was edited, and Lock this post.
fn edit_items(controls: &DataControls) -> Vec<MenuEntry> {
    let post = &controls.post_id;
    let edit = controls.own.then(|| item(ids::EDIT, MenuText::key("data.menu.edit"), LucideIcon::Pencil, DataEvent::EditPost(post.clone()), &controls.on_event));
    let versions = super::versions_menu::versions_submenu(controls).map(MenuEntry::from);
    let lock = super::versions_menu::lock_item(controls).map(MenuEntry::from);
    edit.map(MenuEntry::from).into_iter().chain(versions).chain(lock).collect()
}

/// N2 margin reply and N6 what-if fork: never on a locked post (nothing quotes its text).
fn unlocked_item(controls: &DataControls, id: &'static str, key: &'static str, icon: LucideIcon, event: DataEvent) -> Option<MenuItem> {
    (!controls.locked).then(|| item(id, MenuText::key(key), icon, event, &controls.on_event))
}

/// U-17: "Ask this agent again" on an agent's post that can be asked again.
fn ask_again_item(controls: &DataControls) -> Option<MenuItem> {
    controls.facts.ask_again.then(|| item(ids::ASK_AGAIN, MenuText::key("provenance.ask_again_menu"), LucideIcon::Sparkles, DataEvent::AskAgain(controls.post_id.clone()), &controls.on_event))
}

/// N9: "Ask the room" on the user's own post, once.
fn ask_room_item(controls: &DataControls) -> Option<MenuItem> {
    let open = controls.own && !controls.facts.asked && !controls.locked;
    open.then(|| item(ids::ASK_ROOM, MenuText::key("posts.question.menu"), LucideIcon::Users, DataEvent::Question(QuestionEvent::Ask(controls.post_id.clone())), &controls.on_event))
}

fn keep_entries(controls: &DataControls) -> Vec<MenuEntry> {
    let mut keep: Vec<MenuEntry> = vec![bookmark_item(controls).into(), collections_submenu(controls).into()];
    keep.extend(super::idea_menu::series_entry(controls));
    keep.extend(super::garden_menu::garden_entry(controls));
    keep.extend(super::state_menu::entry_submenu(controls).map(MenuEntry::from));
    keep.extend(super::idea_menu::repin_item(controls).map(MenuEntry::from));
    keep.extend(super::care_menu::distill_items(controls).map(MenuEntry::from));
    keep.extend(super::rules_menu::rules_submenu(controls).map(MenuEntry::from)); // if-then posts
    keep.extend(crate::ui::features::properties::menu::properties_submenu(controls).map(MenuEntry::from)); // post properties
    keep.extend(crate::ui::features::frames::post_menu::frame_submenu(controls).map(MenuEntry::from)); // frames
    keep
}

/// The data entries of the post `controls` describe.
pub fn data_menu(controls: &DataControls) -> DataMenu {
    let post = &controls.post_id;
    let mut edit = edit_items(controls);
    edit.extend(crate::ui::features::text_studio::studio_submenu(controls).map(MenuEntry::from)); // the Text studio
    edit.extend(super::care_menu::correction_item(controls).map(MenuEntry::from));
    edit.extend(super::thought_menu::mind_items(controls).into_iter().map(MenuEntry::from));
    edit.extend(super::versions_menu::revise_submenu(controls).map(MenuEntry::from));
    let mut questions = super::thought_menu::question_items(controls);
    questions.extend(ask_room_item(controls));
    questions.extend(super::thought_menu::answers_item(controls));
    DataMenu {
        respond: unlocked_item(controls, ids::MARGIN, "post.margin.menu", LucideIcon::MessageSquareReply, DataEvent::ReplyInMargin(post.clone())).into_iter().collect(),
        think: [ask_again_item(controls), unlocked_item(controls, ids::BRANCH, "posts.branch.menu", LucideIcon::GitBranch, DataEvent::Branch(super::branch_sheet::BranchEvent::Fork(post.clone()))), unlocked_item(controls, ids::DESIGN_AGENT, "conjure.from_post.menu", LucideIcon::WandSparkles, DataEvent::DesignAgent(post.clone())), unlocked_item(controls, ids::OPEN_IN_ALCHEMY, "alchemy.post_menu.open", LucideIcon::FlaskConical, DataEvent::OpenInAlchemy(post.clone()))].into_iter().flatten().collect(),
        frames: if controls.locked { Vec::new() } else { crate::ui::features::frames::menus::family_submenus(post, &controls.on_event) }.into_iter().chain(super::canvas_menu::canvas_submenu(controls)).collect(), // frames; research canvases
        review: super::thought_menu::words_item(controls).into_iter().collect(),
        questions,
        terms: super::thought_menu::glossary_items(controls),
        keep: keep_entries(controls),
        lifecycle: super::lifecycle_menu::lifecycle_entries(controls),
        expiry: super::lifecycle_menu::auto_delete_submenu(controls),
        view: [super::thought_menu::translation_item(controls), super::thought_menu::lens_item(controls), super::care_menu::transcribe_item(controls)].into_iter().flatten().collect(),
        audience: super::idea_menu::audience_submenu(controls),
        publish: super::publish_menu::publish_submenu(controls),
        edit,
        retract: super::care_menu::retract_item(controls),
    }
}
