//! The `frames` set: the demo with five frames worked on over a few days (an Eisenhower matrix,
//! a decision matrix, a fishbone, a reinforcing loop and a Minto pyramid), for the pictures of
//! the Frames guide. Frames and pieces keep fixed ids (`<frame>_<n>`), so loading the set twice
//! gives the same vault and the shots can open them. The week's board is then rearranged
//! through the store, so its history holds versions, and it sits on the demo's canvas.

use crate::domain::frames::{FrameSpec, Place, Quadrant, Slot, TableEdit, ToolKey};
use crate::domain::post::PostKind;
use crate::domain::{Post, PostId};
use crate::error::Result;
use crate::state::AppState;
use jiff::{Timestamp, ToSpan};

/// The frames the shots open.
pub const WEEK: &str = "demo_frame_week";
pub const TRANSLATION: &str = "demo_frame_translation";
pub const READING: &str = "demo_frame_reading";
pub const LOOP: &str = "demo_frame_loop";
pub const SEMINAR: &str = "demo_frame_seminar";

const NETWORK: &str = "net_philosophy";
const AUTHOR: &str = "user_main";
/// The published post the week board links (a scheduled one would stay off the board).
const LINKED: &str = "demo_p26";

/// Each frame: its id, its tool, its question and how many hours ago it was started.
const FRAMES: [(&str, ToolKey, &str, i64); 5] = [
    (SEMINAR, ToolKey::MintoPyramid, "What do I tell the group about Part III?", 96),
    (LOOP, ToolKey::ReinforcingLoop, "Why do I read more when I write more?", 72),
    (READING, ToolKey::Ishikawa, "Why does the reading group stall in Part II?", 48),
    (TRANSLATION, ToolKey::DecisionMatrix, "Which translation should the group read?", 24),
    (WEEK, ToolKey::Eisenhower, "What should I work on this week?", 5),
];

/// The decision matrix: its cells (row 0 the criteria, column 0 the options) and the weights.
const CELLS: [(u8, u8, &str); 15] = [
    (0, 1, "Close to the Latin"),
    (0, 2, "Easy to read"),
    (0, 3, "Costs little"),
    (1, 0, "Curley"),
    (2, 0, "Shirley"),
    (3, 0, "Elwes, free online"),
    (1, 1, "5 — keeps Spinoza's own terms"),
    (1, 2, "4 — clear notes on every term"),
    (1, 3, "3 — one volume, not cheap"),
    (2, 1, "4 — close, a few terms modernised"),
    (2, 2, "4 — reads smoothly"),
    (2, 3, "4 — a cheap paperback"),
    (3, 1, "2 — old and loose in places"),
    (3, 2, "2 — long Victorian sentences"),
    (3, 3, "5 — free to download"),
];
const WEIGHTS: [(u8, u8); 3] = [(1, 5), (2, 3), (3, 2)];

/// The loop's variables, each feeding the next and the last the first.
const VARIABLES: [&str; 4] = ["Posts I write", "Replies from agents", "Questions I want to follow", "Pages I read"];

/// One frame and the pieces written on it, ten minutes apart from when it was started.
struct Pen {
    frame: Post,
    pieces: Vec<Post>,
    at: Timestamp,
}

impl Pen {
    fn start(index: usize, now: Timestamp) -> Result<Self> {
        let (id, tool, question, hours) = FRAMES[index];
        let at = now - hours.hours();
        let post = Post::create_with_attachments(id, NETWORK, AUTHOR, question, None, None, None, None, None)?;
        Ok(Self { frame: Post { created_at: at, kind: PostKind::Frame(Box::new(FrameSpec::new(tool, None))), ..post }, pieces: Vec::new(), at })
    }

    fn write(&mut self, place: Place, text: &str) -> Result<PostId> {
        self.at += 10.minutes();
        let id = PostId::new(format!("{}_{}", self.frame.id, self.pieces.len() + 1));
        let mut piece = Post::create_reply(id.clone(), NETWORK, AUTHOR, text, self.frame.id.clone(), None, None)?;
        (piece.created_at, piece.extras.slot) = (self.at, Some(Slot::at(place)));
        self.pieces.push(piece);
        Ok(id)
    }

    /// Publishes the frame and its pieces; returns the frame's id.
    fn publish(self, state: &mut AppState) -> Result<PostId> {
        let id = self.frame.id.clone();
        let frame = Post { replies_count: self.pieces.len(), ..self.frame };
        state.publish_batch(std::iter::once(frame).chain(self.pieces).collect())?;
        Ok(id)
    }
}

pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    seminar(state, Pen::start(0, now)?)?;
    habit_loop(state, Pen::start(1, now)?)?;
    reading(Pen::start(2, now)?)?.publish(state)?;
    translation(state, Pen::start(3, now)?)?;
    week(state, Pen::start(4, now)?, now)?;
    state.place_on_canvas(&PostId::new(super::canvas::CANVAS), &PostId::new(WEEK)).map(drop)
}

fn seminar(state: &mut AppState, mut pen: Pen) -> Result<()> {
    pen.write(Place::Rung(0), "Read Part III slowly: two propositions a week")?;
    pen.write(Place::Rung(1), "The definitions of the affects build on each other")?;
    pen.write(Place::Rung(1), "Our pace in Part II left gaps we keep tripping on")?;
    pen.write(Place::Rung(2), "We reread II p13 three times before it made sense")?;
    let frame = pen.publish(state)?;
    state.link_piece(&frame, &PostId::new("demo_p36"), Place::Rung(2))
}

fn habit_loop(state: &mut AppState, mut pen: Pen) -> Result<()> {
    let ids = VARIABLES.iter().map(|text| pen.write(Place::Node, text)).collect::<Result<Vec<_>>>()?;
    let frame = pen.publish(state)?;
    for (index, from) in ids.iter().enumerate() {
        state.connect_pieces(&frame, from, &ids[(index + 1) % ids.len()])?;
    }
    Ok(())
}

fn reading(mut pen: Pen) -> Result<Pen> {
    let late = pen.write(Place::Lane(0), "Half the group joins late")?;
    pen.write(Place::Branch { parent: Some(late) }, "The meeting clashes with work on Tuesdays")?;
    pen.write(Place::Lane(1), "One proposition a week loses the thread")?;
    pen.write(Place::Lane(3), "Two translations, two sets of terms")?;
    pen.write(Place::Lane(4), "Nobody checks who has done the reading")?;
    pen.write(Place::Lane(5), "The room is free only every other week")?;
    Ok(pen)
}

fn translation(state: &mut AppState, mut pen: Pen) -> Result<()> {
    for (row, col, text) in CELLS {
        pen.write(Place::Cell { row, col }, text)?;
    }
    let frame = pen.publish(state)?;
    WEIGHTS.iter().try_for_each(|&(col, weight)| state.edit_table(&frame, &TableEdit::Weight { col, weight }))
}

/// The week's board, then three changes that each keep a version: a post linked in and two
/// pieces moved to where they belong.
fn week(state: &mut AppState, mut pen: Pen, now: Timestamp) -> Result<()> {
    let at = Place::Quadrant;
    pen.write(at(Quadrant::TopLeft), "Finish Part II of the Ethics before Friday")?;
    pen.write(at(Quadrant::TopLeft), "Send the three discussion questions to the group")?;
    let notes = pen.write(at(Quadrant::TopLeft), "Write up the Tractatus notes, 4.0 to 4.1")?;
    let curley = pen.write(at(Quadrant::TopRight), "Ask who brings the Curley translation")?;
    pen.write(at(Quadrant::BottomRight), "Re-sort the reading log by colour")?;
    let frame = pen.publish(state)?;
    let later = |minutes: i64| now - (4 * 60 - minutes).minutes();
    crate::time::with_now(later(0), || state.link_piece(&frame, &PostId::new(LINKED), at(Quadrant::TopRight)))?;
    crate::time::with_now(later(20), || state.move_piece(&frame, &notes, at(Quadrant::TopRight)))?;
    crate::time::with_now(later(40), || state.move_piece(&frame, &curley, at(Quadrant::BottomLeft)))
}
