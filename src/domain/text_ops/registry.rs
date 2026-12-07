//! The registry: every operator, in menu order, grouped by family.

use super::catalog::*;
use super::ops::*;
use super::{Family, TextOp};

static OPS: [&(dyn TextOp + 'static); 24] = [
    // Shape
    &Condense,
    &EXPAND,
    &Rhythm,
    // Grammar
    &REGISTER_SHIFT,
    &PointOfView,
    &TENSE_SHIFT,
    &VOICE_SHIFT,
    // Figure
    &DEFAMILIARIZE,
    &METAPHOR,
    &CHIASMUS,
    &ANAPHORA,
    &TRICOLON,
    // Constraint (Oulipo)
    &Lipogram,
    &NPlusSeven,
    &Snowball,
    // Chance
    &CutUp,
    &Erasure,
    // Material
    &TONE_SHIFT,
    &DICTION,
    &PERSONA,
    &TEXTURE_SHIFT,
    // Camera
    &FOCALIZATION,
    &DISTANCE_SHIFT,
    &ZOOM_SHIFT,
];

/// Every operator, in menu order.
pub fn registry() -> &'static [&'static dyn TextOp] {
    &OPS
}

/// The operator with `key`.
pub fn get(key: &str) -> Option<&'static dyn TextOp> {
    OPS.iter().copied().find(|op| op.key() == key)
}

/// The operators of `family`, in menu order.
pub fn by_family(family: Family) -> impl Iterator<Item = &'static dyn TextOp> {
    OPS.iter().copied().filter(move |op| op.family() == family)
}
