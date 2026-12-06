//! Share & copy › Add to publication: the network's latest publications (a click adds the
//! post at the end of one), then "New publication…" starting one with it. Never on a locked
//! post, whose text is sealed.

use super::events::DataEvent;
use super::post_menu::{item, DataControls};
use crate::ui::features::publish::PostPublishEvent;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuSection, MenuSpec, MenuText, Submenu};

pub(super) fn publish_submenu(controls: &DataControls) -> Option<Submenu> {
    if controls.locked {
        return None;
    }
    let post = &controls.post_id;
    let recent = controls.ideas.publications.iter().map(|(publication, title)| {
        let event = DataEvent::Publication(PostPublishEvent::AddPost { post: post.clone(), publication: publication.clone() });
        item(ids::PUBLICATION_ADD, MenuText::plain(title.clone()), LucideIcon::BookOpen, event, &controls.on_event)
    });
    let new = item(ids::PUBLICATION_NEW, MenuText::key("publish.menu.new_with_post"), LucideIcon::Plus, DataEvent::Publication(PostPublishEvent::NewWithPost(post.clone())), &controls.on_event);
    let spec = MenuSpec::new().section(MenuSection::new().entries(recent)).section(MenuSection::new().entry(new));
    Some(Submenu::new(ids::PUBLICATIONS, MenuText::key("publish.menu.add_to"), spec).icon(LucideIcon::Library))
}
