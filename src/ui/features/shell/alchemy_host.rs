//! Alchemy in the shell: the bench, made the first time its place opens, kept in step with
//! the theme and (when posts or collections change) with a fresh library snapshot and the
//! agents, collections and saved graphs its settings choose from.

use super::view::AppView;
use crate::domain::rules::title_of;
use crate::domain::PostId;
use crate::ui::features::alchemy::{AlchemyPanel, Choices};
use gpui_kit::*;
use std::collections::HashMap;

/// What the library was last built from: the post revision and the collection entries.
type Stamp = (u64, usize);

/// The bench and what it was last fed.
pub struct AlchemyHost {
    pub panel: Entity<AlchemyPanel>,
    stamp: Option<Stamp>,
    _subscription: Subscription,
}

impl AppView {
    /// The bench, made on first use.
    pub(super) fn alchemy_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<AlchemyPanel> {
        if let Some(host) = &self.alchemy {
            return host.panel.clone();
        }
        let theme = self.theme.clone();
        let panel = cx.new(|cx| AlchemyPanel::new(theme, window, cx));
        let subscription = cx.subscribe_in(&panel, window, Self::on_alchemy_event);
        self.alchemy = Some(AlchemyHost { panel: panel.clone(), stamp: None, _subscription: subscription });
        self.sync_alchemy(cx);
        panel
    }

    /// The Alchemy place: the bench, or nothing before it was made.
    pub(super) fn alchemy_page(&self) -> AnyElement {
        self.alchemy.as_ref().map_or_else(|| div().into_any_element(), |host| host.panel.clone().into_any_element())
    }

    /// Every collection of the network with the posts it holds, by collection id.
    pub(super) fn alchemy_collections(&self) -> HashMap<String, Vec<PostId>> {
        let network = &self.state.active_network_id;
        self.state.library.collections_of(network).into_iter().map(|collection| {
            let posts = self.data.shelf.entries_of(&collection.id).filter_map(|entry| match &entry.item {
                crate::domain::data::saved::ItemRef::Post(id) => Some(id.clone()),
                _ => None,
            });
            (collection.id.as_str().to_string(), posts.collect())
        }).collect()
    }

    fn alchemy_choices(&self) -> Choices {
        let agents = self.state.current_network_agents().into_iter().map(|agent| (agent.id.as_str().to_string(), agent.name.clone())).collect();
        let collections = self.state.library.collections_of(&self.state.active_network_id).into_iter().map(|c| (c.id.as_str().to_string(), c.name.clone())).collect();
        let graphs = self.state.alchemies().map(|post| (post.id.clone(), title_of(&post.content))).collect();
        Choices { agents, collections, graphs }
    }

    /// Render hook: the theme, then the library and choices when posts or collections changed.
    pub(super) fn sync_alchemy(&mut self, cx: &mut Context<Self>) {
        let Some(host) = &self.alchemy else { return };
        let (panel, theme) = (host.panel.clone(), self.theme.clone());
        panel.update(cx, |panel, cx| panel.set_theme(&theme, cx));
        let stamp = (self.state.index.revision(), self.data.shelf.entries.len());
        if host.stamp == Some(stamp) {
            return;
        }
        let (library, choices) = (self.state.alchemy_library(self.alchemy_collections()), self.alchemy_choices());
        panel.update(cx, |panel, cx| {
            panel.set_library(library, cx);
            panel.set_choices(choices, cx);
        });
        if let Some(host) = self.alchemy.as_mut() {
            host.stamp = Some(stamp);
        }
    }
}
