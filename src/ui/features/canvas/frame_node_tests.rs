use super::events::{CanvasData, CanvasEvent, CardInfo, FrameNode};
use super::frame_node::{art_width, node_look, open_event, NodeLook};
use crate::domain::canvas::Detail;
use crate::domain::frames::ToolKey;
use crate::domain::PostId;
use std::collections::HashMap;

fn info(frame: Option<FrameNode>) -> CardInfo {
    CardInfo { title: "Which job?".into(), body: "".into(), author: None, author_name: "".into(), badge: None, frame }
}

const BOARD: Option<FrameNode> = Some(FrameNode { tool: ToolKey::Eisenhower, pieces: 3 });

#[test]
fn a_frame_shows_its_board_close_in_and_stays_a_compact_card_far_out() {
    let frame = info(BOARD);
    assert_eq!(node_look(Some(&frame), Detail::Full), NodeLook::Board { open: true });
    assert_eq!(node_look(Some(&frame), Detail::Summary), NodeLook::Board { open: false });
    assert_eq!(node_look(Some(&frame), Detail::Title), NodeLook::Plain);
    assert_eq!(node_look(Some(&frame), Detail::Block), NodeLook::Plain);
}

#[test]
fn a_folded_frame_stays_compact() {
    let frame = info(BOARD);
    assert_eq!(node_look(Some(&frame), Detail::at(2.0, true)), NodeLook::Plain);
    assert_eq!(node_look(Some(&frame), Detail::at(2.0, false)), NodeLook::Board { open: true });
}

#[test]
fn ordinary_posts_and_unknown_cards_keep_their_words() {
    assert_eq!(node_look(Some(&info(None)), Detail::Full), NodeLook::Plain);
    assert_eq!(node_look(None, Detail::Full), NodeLook::Plain);
}

#[test]
fn opening_a_frame_card_opens_its_board_and_any_other_its_thread() {
    let (frame, note, missing) = (PostId::new("frame"), PostId::new("note"), PostId::new("gone"));
    let data = CanvasData { cards: HashMap::from([(frame.clone(), info(BOARD)), (note.clone(), info(None))]), ..Default::default() };
    assert_eq!(open_event(&data, frame.clone()), CanvasEvent::OpenFrame(frame));
    assert_eq!(open_event(&data, note.clone()), CanvasEvent::OpenPost(note));
    assert_eq!(open_event(&data, missing.clone()), CanvasEvent::OpenPost(missing));
}

#[test]
fn the_board_picture_grows_with_the_card_up_to_its_size() {
    assert!((art_width(100.0, 96.0) - 40.0).abs() < 0.01);
    assert!((art_width(600.0, 96.0) - 96.0).abs() < 0.01);
    assert_eq!(art_width(-10.0, 96.0), 0.0);
}
