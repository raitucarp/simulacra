//! The particles of a celebration: thrown up from behind the card, falling and fading. Where
//! each is follows from the seed and the time alone, so nothing is kept between frames.

use crate::theme::ThemeTokens;
use crate::ui::features::insights::chart::paint::dot;
use crate::ui::features::insights::chart::palette::{faded, series};
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::{canvas, AnyElement, IntoElement, Styled};
use std::f32::consts::TAU;

/// Particles of one burst.
pub const PARTICLES: usize = 64;
/// How far they are thrown and fall, as shares of the field's height.
const REACH: f32 = 0.85;
const GRAVITY: f32 = 0.9;
/// Where they start, as a share of the field's height.
const ORIGIN: f32 = 0.4;
/// Smallest particle, as a share of the token size.
const MIN_SIZE: f32 = 0.4;
const HALF: f32 = 2.0;

/// A particle at one moment, around the origin in shares of the field's height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub offset: (f32, f32),
    pub opacity: f32,
    /// Share of the full size.
    pub size: f32,
    /// Which series colour it takes.
    pub colour: usize,
}

/// A stable fraction in 0..1 for `index` (SplitMix64's mixer).
fn fraction(seed: u64, index: u64) -> f32 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(index.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % 10_000) as f32 / 10_000.0
}

/// Every particle of burst `seed` at `time` (0: the start, 1: gone).
pub fn burst(seed: u64, time: f32) -> Vec<Particle> {
    let time = time.clamp(0.0, 1.0);
    (0..PARTICLES)
        .map(|i| {
            let at = |slot: u64| fraction(seed, i as u64 * 4 + slot);
            let angle = at(0) * TAU;
            let speed = REACH * (MIN_SIZE + (1.0 - MIN_SIZE) * at(1));
            let offset = (angle.cos() * speed * time, angle.sin() * speed * time / HALF + GRAVITY * time * time - speed * time / HALF);
            Particle { offset, opacity: 1.0 - time, size: MIN_SIZE + (1.0 - MIN_SIZE) * at(2), colour: i }
        })
        .collect()
}

/// The burst painted over its field.
pub(super) fn burst_canvas(seed: u64, time: f32, theme: ThemeTokens) -> AnyElement {
    canvas(|_, _, _| (), move |bounds, (), window, _| {
        let frame = Frame::from(bounds);
        let origin = (frame.x + frame.width / HALF, frame.y + frame.height * ORIGIN);
        for particle in burst(seed, time) {
            let at = (origin.0 + particle.offset.0 * frame.height, origin.1 + particle.offset.1 * frame.height);
            let radius = theme.journey_particle.as_f32() * particle.size / HALF;
            dot(window, at, radius, faded(series(particle.colour, &theme), particle.opacity), None);
        }
    })
    .size_full()
    .into_any_element()
}
