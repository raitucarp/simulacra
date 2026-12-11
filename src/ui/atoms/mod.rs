//! Atomic UI primitives (the fundamental building blocks).

pub mod avatar;
pub mod avatar_cache;
pub mod badge;
pub mod char_meter;
pub mod elevation;
pub mod monogram; // U-61: letter avatars on a hue picked from the profile id
pub mod pill;

pub use avatar::{render_avatar, render_profile_avatar};
pub use avatar_cache::forget_avatar;
pub use badge::{agent_label, ai_label, render_role_badge};
pub use char_meter::{render_char_meter, render_char_meter_of};
pub use elevation::ElevationExt;
pub use monogram::{monogram_tint, render_monogram};
pub use pill::{render_hashtag_span, render_obsidian_pill};
