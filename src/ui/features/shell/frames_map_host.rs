//! Map-shaped boards in the shell: the link being drawn, the link whose own words are being
//! written, the concept-map piece being dragged, and the [`MapView`] the board renders.

use super::view::AppView;
use crate::domain::frames::{link_style, FrameSpec, Spot};
use crate::domain::PostId;
use crate::ui::features::frames::{MapView, PieceView};
use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// A concept-map piece being dragged: grabbed at a window point from its spot, and where it
/// is now.
#[derive(Debug, Clone, PartialEq)]
pub struct Drag {
    pub piece: PostId,
    pub from: (i32, i32),
    pub start: Spot,
    pub now: Spot,
}

/// What a map-shaped board keeps while open.
#[derive(Default)]
pub struct MapHost {
    /// The piece a link is being drawn from.
    pub linking: Option<PostId>,
    /// The link whose own words are being written, and its field.
    pub naming: Option<(u32, Entity<InputState>)>,
    pub drag: Option<Drag>,
    pub(super) subscriptions: Vec<Subscription>,
}

impl MapHost {
    /// Forgets everything (the board closed or changed).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

impl AppView {
    /// The links, spots and suggestions of the map-shaped board of `spec` showing `pieces`.
    pub(super) fn map_view(&self, spec: &FrameSpec, pieces: &[PieceView]) -> MapView<'_> {
        if link_style(spec.tool).is_none() {
            return MapView::default();
        }
        let on_board = |id: &PostId| pieces.iter().any(|piece| &piece.id == id);
        let host = &self.frames.map;
        let mut spots: Vec<(PostId, Spot)> = pieces.iter().filter_map(|piece| Some((piece.id.clone(), spec.spot(&piece.id)?))).collect();
        if let Some(drag) = &host.drag {
            spots.retain(|(id, _)| id != &drag.piece);
            spots.push((drag.piece.clone(), drag.now));
        }
        let suggestions = pieces.iter().filter(|piece| !piece.linked).filter_map(|piece| {
            let suggestion = self.state.get_post(&piece.id)?.extras.slot.as_ref()?.suggests.clone()?;
            on_board(&suggestion.other).then(|| (piece.id.clone(), suggestion))
        });
        MapView {
            edges: spec.edges.iter().filter(|edge| on_board(&edge.from) && on_board(&edge.to)).cloned().collect(),
            linking: host.linking.clone(),
            naming: host.naming.as_ref().map(|(id, input)| (*id, input)),
            spots,
            dragging: host.drag.as_ref().map(|drag| drag.piece.clone()),
            suggestions: suggestions.collect(),
        }
    }
}
