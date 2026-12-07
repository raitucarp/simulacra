//! The deterministic operators: the same text and parameters always give the same result.

mod condense;
mod cut_up;
mod erasure;
mod lipogram;
mod n_plus_7;
mod nouns;
mod point_of_view;
mod pov_forms;
mod rhythm;
mod rng;
mod snowball;

pub use condense::Condense;
pub use cut_up::CutUp;
pub use erasure::Erasure;
pub use lipogram::Lipogram;
pub use n_plus_7::NPlusSeven;
pub use point_of_view::PointOfView;
pub use rhythm::Rhythm;
pub use snowball::Snowball;
