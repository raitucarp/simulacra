//! Sources: posts read from the library (a post, a thread, a collection, a frame's pieces, a
//! search, a tag, an agent's posts), and constants typed on the node (clipboard text, a
//! number, a seed).

use super::super::eval::Problem;
use super::super::kind::NodeKind;
use super::super::library::Library;
use super::super::value::Value;
use super::Args;
use crate::domain::PostId;

/// Most posts a gathering source reads (a search or tag can match thousands).
pub const MAX_SOURCE_POSTS: usize = 200;

pub(super) fn run(args: &Args) -> Result<Vec<Value>, Problem> {
    let node = args.node;
    let library = args.library;
    let ids: Vec<PostId> = match node.kind {
        NodeKind::Post => single(&node.text("post"), args)?,
        NodeKind::Thread => {
            let root = node.text("post");
            if root.is_empty() {
                Vec::new()
            } else {
                library.thread(&PostId::new(root))
            }
        }
        NodeKind::Collection => library.collection(&node.text("collection")),
        NodeKind::Frame => return Ok(frame(&node.text("frame"), library)),
        NodeKind::Search => non_blank(&node.text("query")).map(|query| library.search(&query)).unwrap_or_default(),
        NodeKind::Tag => non_blank(&node.text("tag")).map(|tag| library.tagged(tag.trim_start_matches('#'))).unwrap_or_default(),
        NodeKind::AgentPosts => non_blank(&node.text("agent")).map(|agent| library.by_agent(&agent)).unwrap_or_default(),
        NodeKind::ConstNumber => return Ok(vec![Value::Number(node.number("value"))]),
        NodeKind::ConstSeed => return Ok(vec![Value::Seed(node.number("seed").abs() as u64)]),
        _ => return Ok(vec![Value::Text(node.text("text"))]),
    };
    let ids: Vec<PostId> = ids.into_iter().take(MAX_SOURCE_POSTS).collect();
    let text = ids.iter().filter_map(|id| library.post_text(id)).collect::<Vec<_>>().join("\n");
    Ok(vec![Value::Posts(ids), Value::Text(text)])
}

/// The post named by a node (none yet when unset; an error when it is gone).
fn single(id: &str, args: &Args) -> Result<Vec<PostId>, Problem> {
    if id.is_empty() {
        return Ok(Vec::new());
    }
    let id = PostId::new(id);
    match args.library.post_text(&id) {
        Some(_) => Ok(vec![id]),
        None => Err(Problem::MissingSource),
    }
}

fn non_blank(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// The pieces of frame `id` in board order, and their text with each place's name above the
/// pieces it holds ("Quick wins:"), so a prompt reads the board as it is laid out.
fn frame(id: &str, library: &dyn Library) -> Vec<Value> {
    let Some(frame) = non_blank(id).map(PostId::new) else { return vec![Value::Posts(Vec::new()), Value::Text(String::new())] };
    let ids: Vec<PostId> = library.frame(&frame).into_iter().take(MAX_SOURCE_POSTS).collect();
    let (mut lines, mut last): (Vec<String>, Option<String>) = (Vec::new(), None);
    for piece in &ids {
        let Some(text) = library.post_text(piece) else { continue };
        let place = library.piece_place(&frame, piece);
        if let Some(name) = place.as_ref().filter(|_| place != last) {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push(format!("{name}:"));
        }
        lines.push(text);
        last = place;
    }
    vec![Value::Posts(ids), Value::Text(lines.join("\n"))]
}
