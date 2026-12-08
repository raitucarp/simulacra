//! What a canvas holds, stored as its post's `kind_json`: the posts placed on it, the groups
//! that frame them, and the connections between them. Field names are persisted: never
//! rename one; every field reads back with a default so older canvases always open.

use super::geometry::{BoardRect, CARD_WIDTH, COLLAPSED_HEIGHT, EXPANDED_HEIGHT, MAX_CARD_WIDTH, MIN_CARD_WIDTH};
pub use super::groups::CanvasGroup;
use super::link::Connection;
use super::templates::Template;
use crate::domain::post::Tint;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

/// A post placed on the board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasItem {
    pub post: PostId,
    pub x: i32,
    pub y: i32,
    #[serde(default = "default_width")]
    pub width: i32,
    /// Only the title line shows.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub collapsed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::domain::post::lenient_tint")]
    pub tint: Option<Tint>,
    /// A sticky note written on this canvas (still an ordinary post of the user's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sticky: bool,
}

const fn default_width() -> i32 {
    CARD_WIDTH
}

impl CanvasItem {
    /// `post` at (`x`, `y`) in the default size.
    pub fn at(post: &PostId, x: i32, y: i32) -> Self {
        Self { post: post.clone(), x, y, width: CARD_WIDTH, collapsed: false, tint: None, sticky: false }
    }

    /// The card's rectangle on the board.
    pub fn rect(&self) -> BoardRect {
        let height = if self.collapsed { COLLAPSED_HEIGHT } else { EXPANDED_HEIGHT };
        BoardRect::new(self.x, self.y, self.width.clamp(MIN_CARD_WIDTH, MAX_CARD_WIDTH), height)
    }
}

/// Everything on one canvas.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasSpec {
    pub items: Vec<CanvasItem>,
    pub groups: Vec<CanvasGroup>,
    pub links: Vec<Connection>,
    /// The starter board it began from, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<Template>,
}

impl CanvasSpec {
    pub fn item(&self, post: &PostId) -> Option<&CanvasItem> {
        self.items.iter().find(|item| &item.post == post)
    }

    pub fn item_mut(&mut self, post: &PostId) -> Option<&mut CanvasItem> {
        self.items.iter_mut().find(|item| &item.post == post)
    }

    pub fn holds(&self, post: &PostId) -> bool {
        self.item(post).is_some()
    }

    /// A fresh id for a group or connection.
    pub fn next_id(&self) -> u32 {
        let groups = self.groups.iter().map(|group| group.id);
        groups.chain(self.links.iter().map(|link| link.id)).max().map_or(1, |id| id + 1)
    }

    /// Places `item`; a post already on the canvas only moves there. Returns whether it is new.
    pub fn place(&mut self, item: CanvasItem) -> bool {
        match self.item_mut(&item.post) {
            Some(existing) => {
                (existing.x, existing.y) = (item.x, item.y);
                false
            }
            None => {
                self.items.push(item);
                true
            }
        }
    }

    /// Takes `post` off the canvas with its connections (the post itself stays).
    pub fn remove(&mut self, post: &PostId) -> bool {
        let before = self.items.len();
        self.items.retain(|item| &item.post != post);
        self.links.retain(|link| !link.touches(post));
        before != self.items.len()
    }

    /// Moves every post of `posts` by (`dx`, `dy`).
    pub fn shift(&mut self, posts: &[PostId], (dx, dy): (i32, i32)) {
        for item in self.items.iter_mut().filter(|item| posts.contains(&item.post)) {
            item.x += dx;
            item.y += dy;
        }
    }

    /// The posts whose cards overlap `area`.
    pub fn posts_in(&self, area: &BoardRect) -> Vec<PostId> {
        self.items.iter().filter(|item| item.rect().overlaps(area)).map(|item| item.post.clone()).collect()
    }

    /// The topmost card under `point` (the last placed is drawn last, so it wins).
    pub fn post_at(&self, point: (i32, i32)) -> Option<&PostId> {
        self.items.iter().rev().find(|item| item.rect().contains(point)).map(|item| &item.post)
    }

    /// The bounds of every card and group.
    pub fn bounds(&self) -> Option<BoardRect> {
        let rects: Vec<BoardRect> = self.items.iter().map(CanvasItem::rect).chain(self.groups.iter().map(|group| group.rect)).collect();
        BoardRect::bounds(&rects)
    }

    /// The bounds of the cards of `posts`.
    pub fn bounds_of(&self, posts: &[PostId]) -> Option<BoardRect> {
        let rects: Vec<BoardRect> = self.items.iter().filter(|item| posts.contains(&item.post)).map(CanvasItem::rect).collect();
        BoardRect::bounds(&rects)
    }

    /// The posts of the canvas, in placing order.
    pub fn posts(&self) -> impl Iterator<Item = &PostId> {
        self.items.iter().map(|item| &item.post)
    }
}
