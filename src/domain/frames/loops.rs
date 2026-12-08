//! Feedback loops in a frame's signed links: every closed path of arrows, and what kind of
//! loop it is. A loop with an even number of − links reinforces itself (R: change feeds more
//! of the same); an odd number balances (B: change is pushed back toward a goal). A loop with
//! an unsigned link cannot be read yet.

use super::links::{PieceLink, Sign};
use crate::domain::PostId;

/// Most loops listed (a dense map has very many).
pub const MAX_LOOPS: usize = 12;
/// Most links in one loop that is looked for.
const MAX_LENGTH: usize = 8;

/// What a feedback loop does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopKind {
    /// R: change feeds more change the same way.
    Reinforcing,
    /// B: change is pushed back.
    Balancing,
}

impl LoopKind {
    /// The kind of a loop whose links carry `signs` (`None` when one is unsigned or there are
    /// none).
    pub fn of_signs(signs: impl IntoIterator<Item = Option<Sign>>) -> Option<Self> {
        let mut minus = 0usize;
        let mut any = false;
        for sign in signs {
            any = true;
            minus += usize::from(sign? == Sign::Minus);
        }
        any.then_some(if minus.is_multiple_of(2) { Self::Reinforcing } else { Self::Balancing })
    }

    /// "R" or "B".
    pub const fn letter(self) -> &'static str {
        match self {
            Self::Reinforcing => "R",
            Self::Balancing => "B",
        }
    }

    /// Its locale key part (`reinforcing`, `balancing`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Reinforcing => "reinforcing",
            Self::Balancing => "balancing",
        }
    }
}

/// One closed path of links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackLoop {
    /// The pieces in order, from the first one listed.
    pub pieces: Vec<PostId>,
    /// The links in order (`links[i]` goes from `pieces[i]` to the next).
    pub links: Vec<u32>,
    pub kind: Option<LoopKind>,
}

/// The pieces of `edges`, in the order they first appear.
fn nodes(edges: &[PieceLink]) -> Vec<&PostId> {
    let mut out: Vec<&PostId> = Vec::new();
    for post in edges.iter().flat_map(|edge| [&edge.from, &edge.to]) {
        if !out.contains(&post) {
            out.push(post);
        }
    }
    out
}

struct Search<'a> {
    edges: &'a [PieceLink],
    order: Vec<&'a PostId>,
    found: Vec<FeedbackLoop>,
}

impl Search<'_> {
    fn rank(&self, post: &PostId) -> usize {
        self.order.iter().position(|node| *node == post).unwrap_or(usize::MAX)
    }

    /// Walks on from the last piece of `path`, closing loops back at `path[0]`; only pieces
    /// ranked after the start are entered, so each loop is found once.
    fn walk(&mut self, path: &mut Vec<usize>, start: usize) {
        let edges = self.edges;
        let at = match path.last() {
            Some(i) => &edges[*i].to,
            None => self.order[start],
        };
        for (index, edge) in edges.iter().enumerate().filter(|(_, edge)| &edge.from == at) {
            if self.found.len() >= MAX_LOOPS {
                return;
            }
            let next = self.rank(&edge.to);
            let seen = path.iter().any(|i| edges[*i].from == edge.to);
            if next == start {
                path.push(index);
                self.found.push(close(edges, path));
                path.pop();
            } else if next > start && !seen && path.len() + 1 < MAX_LENGTH {
                path.push(index);
                self.walk(path, start);
                path.pop();
            }
        }
    }
}

fn close(edges: &[PieceLink], path: &[usize]) -> FeedbackLoop {
    let links: Vec<&PieceLink> = path.iter().map(|i| &edges[*i]).collect();
    FeedbackLoop { pieces: links.iter().map(|edge| edge.from.clone()).collect(), links: links.iter().map(|edge| edge.id).collect(), kind: LoopKind::of_signs(links.iter().map(|edge| edge.sign)) }
}

/// Every feedback loop of `edges` (at most [`MAX_LOOPS`]), shortest first.
pub fn find_loops(edges: &[PieceLink]) -> Vec<FeedbackLoop> {
    let mut search = Search { edges, order: nodes(edges), found: Vec::new() };
    for start in 0..search.order.len() {
        search.walk(&mut Vec::new(), start);
    }
    let mut found = search.found;
    found.sort_by_key(|found| found.links.len());
    found
}

/// The loop a feedback-loop board is about: its longest loop (the first listed of those).
pub fn main_loop(edges: &[PieceLink]) -> Option<FeedbackLoop> {
    let loops = find_loops(edges);
    let longest = loops.iter().map(|found| found.links.len()).max()?;
    loops.into_iter().find(|found| found.links.len() == longest)
}
