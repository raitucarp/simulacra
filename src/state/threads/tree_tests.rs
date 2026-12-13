//! U-48: the conversation fetches and counts replies at every depth, pages long threads and
//! notices a parent that is no longer here.

use super::*;
use crate::domain::PostId;
use crate::state::AppState;

/// `root` with a chain of `depth` replies under it, each answering the one before.
fn chain(state: &mut AppState, depth: usize) -> Vec<PostId> {
    let mut ids = vec![state.submit_post("root").expect("root")];
    for level in 0..depth {
        let parent = ids.last().cloned().expect("a parent");
        ids.push(state.submit_reply(&parent, &format!("level {level}"), None, None).expect("reply"));
    }
    ids
}

#[test]
fn replies_are_fetched_and_counted_at_every_depth() {
    let mut state = AppState::new_in_memory();
    let ids = chain(&mut state, 6);
    let focused = state.get_post(&ids[0]).expect("root");
    let full = build_conversation(&state, focused, ReplyLimits::UNLIMITED);
    assert_eq!(full.rows.iter().map(|row| row.depth).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5, 6]);
    assert!(full.rows.iter().zip(&ids).all(|(row, parent)| &row.parent.id == parent), "each row knows the post it answers");
    let preview = build_conversation(&state, focused, ReplyLimits { direct: 4, nested: 1, rows: usize::MAX });
    assert_eq!((preview.rows.len(), preview.total, preview.hidden), (2, 6, 4), "deeper replies are counted as hidden");
}

#[test]
fn the_row_window_pages_a_long_thread() {
    let mut state = AppState::new_in_memory();
    let root = state.submit_post("root").expect("root");
    for i in 0..30 {
        let reply = state.submit_reply(&root, &format!("reply {i}"), None, None).expect("reply");
        state.submit_reply(&reply, &format!("answer {i}"), None, None).expect("answer");
    }
    let focused = state.get_post(&root).expect("root");
    let page = build_conversation(&state, focused, ReplyLimits { rows: 25, ..ReplyLimits::UNLIMITED });
    assert_eq!((page.rows.len(), page.total, page.hidden, page.direct_total), (25, 60, 35, 30));
    assert_eq!(page.rows[0].depth, 1);
    assert_eq!(page.rows[1].parent.id, page.rows[0].post.id, "an answer follows the reply it answers");
}

#[test]
fn a_long_chain_neither_overflows_nor_loses_a_reply() {
    let mut state = AppState::new_in_memory();
    let ids = chain(&mut state, 3_000);
    let focused = state.get_post(&ids[0]).expect("root");
    let full = build_conversation(&state, focused, ReplyLimits::UNLIMITED);
    assert_eq!((full.rows.len(), full.hidden), (3_000, 0));
}

#[test]
fn a_parent_no_longer_here_is_noticed() {
    let mut state = AppState::new_in_memory();
    let ids = chain(&mut state, 2);
    state.trash_post(&ids[0], jiff::Timestamp::now()).expect("trash the root");
    let focused = state.get_post(&ids[2]).expect("the last reply");
    let conversation = build_conversation(&state, focused, ReplyLimits::UNLIMITED);
    assert_eq!(conversation.ancestors.iter().map(|post| post.id.clone()).collect::<Vec<_>>(), vec![ids[1].clone()]);
    assert!(conversation.parent_missing);
    let first = state.get_post(&ids[1]).expect("the first reply");
    assert!(build_conversation(&state, first, ReplyLimits::UNLIMITED).parent_missing);
    let fresh = state.submit_post("alone").expect("a post");
    assert!(!build_conversation(&state, state.get_post(&fresh).expect("post"), ReplyLimits::UNLIMITED).parent_missing);
}
