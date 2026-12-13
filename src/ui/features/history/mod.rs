//! P17 (U-45): place and history. Where the user has been this session (kept in memory, at
//! most [`MAX_VISITS`] places, forgotten on switching network), so Back and Forward (the title
//! bar's arrows, Alt+← and Alt+→, the mouse's side buttons, the palette) return to a screen as
//! it was left; how far each thread was read; and what shows a jump.
//!
//! - `model`: [`PlaceHistory`], pure data.
//! - `threads`: [`ThreadScroll`], the inspector's scroll per thread.
//! - `render`: the "← Results" chip and the "Moved to …" pill.

mod model;
mod render;
mod threads;

#[cfg(test)]
mod tests;

pub use model::{Arrival, Details, Focus, Place, PlaceHistory, Visit, MAX_VISITS};
pub use render::{history_tooltip, render_jump_pill, render_results_chip, GoCallback, Jump};
pub use threads::{ThreadScroll, MAX_THREADS};
