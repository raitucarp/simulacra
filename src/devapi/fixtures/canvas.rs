//! The demo's research canvas: the morning readings of Spinoza and Weil laid out in two
//! groups, with Socrates' question beside them and typed connections between the posts.

use crate::domain::canvas::{BoardRect, CanvasGroup, CanvasItem, CanvasSpec, Connection, LinkKind};
use crate::domain::post::{PostKind, Tint};
use crate::domain::{Post, PostId};
use crate::error::Result;
use crate::state::AppState;
use jiff::{Timestamp, ToSpan};

/// The canvas post's id, network, author and name.
pub(super) const CANVAS: &str = "demo_canvas";
const NETWORK: &str = "net_philosophy";
const AUTHOR: &str = "user_main";
const NAME: &str = "Morning readings";

/// Where each post sits.
const PLACES: [(&str, i32, i32); 5] = [("demo_p03", 20, 60), ("demo_p04", 320, 60), ("demo_p01", 20, 440), ("demo_p02", 320, 440), ("demo_p05", 720, 240)];
/// The connections: from, to, type.
const LINKS: [(&str, &str, LinkKind); 4] = [
    ("demo_p04", "demo_p03", LinkKind::Answers),
    ("demo_p02", "demo_p01", LinkKind::Supports),
    ("demo_p05", "demo_p03", LinkKind::QuestionFor),
    ("demo_p01", "demo_p03", LinkKind::LeadsTo),
];

fn board() -> CanvasSpec {
    let mut spec = CanvasSpec::default();
    for (post, x, y) in PLACES {
        spec.place(CanvasItem::at(&PostId::new(post), x, y));
    }
    spec.items[4].tint = Some(Tint::Amber);
    spec.groups.push(CanvasGroup { id: 1, label: "Attention".into(), rect: BoardRect::new(0, 0, 600, 320), tint: Some(Tint::Sky), parent: None });
    spec.groups.push(CanvasGroup { id: 2, label: "Reading the Ethics".into(), rect: BoardRect::new(0, 380, 600, 320), tint: Some(Tint::Violet), parent: None });
    for (from, to, kind) in LINKS {
        let _ = spec.connect(Connection::new(0, &PostId::new(from), &PostId::new(to), kind));
    }
    spec
}

/// Publishes the canvas, made two days before `now`.
pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    let post = Post::create_with_attachments(CANVAS.into(), NETWORK.into(), AUTHOR.into(), NAME, None, None, None, None, None)?;
    let made = now.checked_sub(48.hours()).unwrap_or(now);
    state.publish_batch(vec![Post { created_at: made, kind: PostKind::Canvas(Box::new(board())), ..post }]).map(|_| ())
}
