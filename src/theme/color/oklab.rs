//! Mixing in Oklab, the perceptual space gpui interpolates gradients in, so a stop derived
//! between two palette colors looks as far along as it says and never passes through grey.

use super::{SRGB_BREAKPOINT, SRGB_GAMMA, SRGB_LINEAR_SLOPE, SRGB_OFFSET, SRGB_SCALE};
use gpui_kit::Rgba;

type Matrix = [[f32; 3]; 3];

/// Linear sRGB to the cone response (LMS), and the cube-rooted response to Oklab.
const TO_LMS: Matrix = [[0.412_221_47, 0.536_332_55, 0.051_445_995], [0.211_903_5, 0.680_699_5, 0.107_396_96], [0.088_302_46, 0.281_718_85, 0.629_978_7]];
const TO_LAB: Matrix = [[0.210_454_26, 0.793_617_8, -0.004_072_047], [1.977_998_5, -2.428_592_2, 0.450_593_7], [0.025_904_037, 0.782_771_77, -0.808_675_77]];
/// The inverses of the two.
const FROM_LAB: Matrix = [[1.0, 0.396_337_78, 0.215_803_76], [1.0, -0.105_561_346, -0.063_854_17], [1.0, -0.089_484_18, -1.291_485_5]];
const FROM_LMS: Matrix = [[4.076_741_7, -3.307_711_6, 0.230_969_94], [-1.268_438, 2.609_757_4, -0.341_319_38], [-0.004_196_086, -0.703_418_6, 1.707_614_7]];

fn apply(matrix: &Matrix, v: [f32; 3]) -> [f32; 3] {
    matrix.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

fn to_linear(channel: f32) -> f32 {
    if channel <= SRGB_BREAKPOINT {
        channel / SRGB_LINEAR_SLOPE
    } else {
        ((channel + SRGB_OFFSET) / SRGB_SCALE).powf(SRGB_GAMMA)
    }
}

fn to_srgb(linear: f32) -> f32 {
    let channel = if linear <= SRGB_BREAKPOINT / SRGB_LINEAR_SLOPE { linear * SRGB_LINEAR_SLOPE } else { SRGB_SCALE * linear.powf(SRGB_GAMMA.recip()) - SRGB_OFFSET };
    channel.clamp(0.0, 1.0)
}

/// `color` as Oklab lightness, a and b (alpha apart).
fn to_lab(color: Rgba) -> [f32; 3] {
    let lms = apply(&TO_LMS, [color.r, color.g, color.b].map(to_linear));
    apply(&TO_LAB, lms.map(f32::cbrt))
}

/// The point `amount` (0–1) of the way from `from` to `to`, straight through Oklab.
pub fn mix_oklab(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let t = amount.clamp(0.0, 1.0);
    let (a, b) = (to_lab(from), to_lab(to));
    let lab = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    let [r, g, b] = apply(&FROM_LMS, apply(&FROM_LAB, lab).map(|v| v * v * v)).map(to_srgb);
    Rgba { r, g, b, a: from.a + (to.a - from.a) * t }
}
