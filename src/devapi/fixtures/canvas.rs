//! The demo's research canvas: the morning readings of Spinoza and Weil laid out in two
//! groups, with Socrates' question beside them and typed connections between the posts (the
//! demo's "source" property of Weil's post draws one more, dotted). The `canvas` set adds a
//! frame of the week's reading and a sticky note, both on the board.

use crate::domain::canvas::geometry::STICKY_WIDTH;
use crate::domain::canvas::{BoardRect, CanvasGroup, CanvasItem, CanvasSpec, Connection, LinkKind};
use crate::domain::frames::{FrameSpec, Place, Quadrant, Slot, ToolKey};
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

/// The `canvas` set's frame: an Eisenhower matrix of the week's reading, and its pieces.
pub(super) const FRAME: &str = "demo_frame_reading";
const QUESTION: &str = "What do I read this week?";
const PIECES: [(&str, Quadrant, &str); 4] = [
    ("demo_frame_reading_1", Quadrant::TopLeft, "Finish Part I of the Ethics before Friday."),
    ("demo_frame_reading_2", Quadrant::TopRight, "Reread Weil on attention, slowly."),
    ("demo_frame_reading_3", Quadrant::BottomLeft, "Ask Socrates what a definition is for."),
    ("demo_frame_reading_4", Quadrant::BottomRight, "Skim the commentary on the scholia."),
];
/// The sticky note written on the board, and the words on its own connection.
const STICKY: (&str, &str) = ("demo_canvas_sticky", "Weil and Spinoza both ask for patience. The same patience?");
const STICKY_LINK: &str = "asks about";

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
    let post = Post::create_with_attachments(CANVAS, NETWORK, AUTHOR, NAME, None, None, None, None, None)?;
    let made = now.checked_sub(48.hours()).unwrap_or(now);
    state.publish_batch(vec![Post { created_at: made, kind: PostKind::Canvas(Box::new(board())), ..post }]).map(|_| ())
}

/// The frame of the week's reading with a piece in each corner, and the sticky note.
fn frame_and_note() -> Result<Vec<Post>> {
    let frame = Post::create_with_attachments(FRAME, NETWORK, AUTHOR, QUESTION, None, None, None, None, None)?;
    let note = Post::create_with_attachments(STICKY.0, NETWORK, AUTHOR, STICKY.1, None, None, None, None, None)?;
    let mut posts = vec![Post { kind: PostKind::Frame(Box::new(FrameSpec::new(ToolKey::Eisenhower, None))), ..frame }, note];
    for (id, corner, text) in PIECES {
        let mut piece = Post::create_reply(id, NETWORK, AUTHOR, text, FRAME, None, None)?;
        piece.extras.slot = Some(Slot::at(Place::Quadrant(corner)));
        posts.push(piece);
    }
    Ok(posts)
}

/// The `canvas` set: the frame below Socrates' question and the sticky note to the right of
/// it, joined to the reading log by words of the user's own.
pub(super) fn extend(state: &mut AppState) -> Result<()> {
    state.publish_batch(frame_and_note()?)?;
    let canvas = PostId::new(CANVAS);
    let mut spec = state.canvas_spec(&canvas).cloned().unwrap_or_else(board);
    spec.place(CanvasItem::at(&PostId::new(FRAME), 720, 460));
    spec.place(CanvasItem { width: STICKY_WIDTH, sticky: true, ..CanvasItem::at(&PostId::new(STICKY.0), 1020, 240) });
    let mut own = Connection::new(0, &PostId::new(STICKY.0), &PostId::new("demo_p01"), LinkKind::Custom);
    own.label = STICKY_LINK.into();
    let _ = spec.connect(own);
    state.save_canvas(&canvas, spec)
}
