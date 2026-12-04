//! Pixel work of the pack pipeline: keying the magenta backdrop out to alpha, fitting to the
//! canvas, WebP encoding, connected parts and the image checks. Masks, filters and resizes
//! follow Pillow's integer semantics, so the Rust tools key and slice like the original ones.

pub mod background;
pub mod blur;
pub mod checks;
pub mod codec;
pub mod components;
pub mod edges;
pub mod fit;
pub mod keying;
pub mod pixels;
pub mod register;
pub mod resample;
pub mod webp;

pub use background::{estimate_background, flatten, MAGENTA};
pub use checks::{alpha_box, alpha_box_iou, alpha_coverage, alpha_iou, corners_clear, magenta_share, opaque_share};
pub use codec::{encode_webp, encode_webp_lossless, open_image, save_png};
pub use components::{components, kept, remove_specks, significant, Part};
pub use fit::{fit, subject_bbox};
pub use keying::{key_background, key_rgb};
pub use register::register;
