//! [`Family`]: how the operators are grouped (each family has its own picture).

/// A group of operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// Length and rhythm: condense, expand, sentence-length smoothing.
    Shape,
    /// Register, point of view, tense, voice.
    Grammar,
    /// Figures of speech: defamiliarizing, conceptual metaphor, chiasmus, anaphora, tricolon.
    Figure,
    /// Oulipo constraints: lipogram, N+7, snowball.
    Constraint,
    /// Chance: cut-up and erasure.
    Chance,
    /// The Material tab: tone, diction, persona voice, texture.
    Material,
    /// The Camera tab: focalization, narrative distance, zoom.
    Camera,
}

impl Family {
    pub const ALL: [Self; 7] = [Self::Shape, Self::Grammar, Self::Figure, Self::Constraint, Self::Chance, Self::Material, Self::Camera];

    /// Stable key (locale keys `studio.family.<key>`, element ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Grammar => "grammar",
            Self::Figure => "figure",
            Self::Constraint => "constraint",
            Self::Chance => "chance",
            Self::Material => "material",
            Self::Camera => "camera",
        }
    }

    /// Icon key of the family.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Shape => "pencil-ruler",
            Self::Grammar => "type",
            Self::Figure => "book-open-text",
            Self::Constraint => "puzzle",
            Self::Chance => "dices",
            Self::Material => "palette",
            Self::Camera => "eye",
        }
    }

    /// Art key of the family's picture (`illustrations/studio/<key>.svg`).
    pub const fn art(self) -> &'static str {
        match self {
            Self::Shape => "studio/shape",
            Self::Grammar => "studio/grammar",
            Self::Figure => "studio/figure",
            Self::Constraint => "studio/constraint",
            Self::Chance => "studio/chance",
            Self::Material => "studio/material",
            Self::Camera => "studio/camera",
        }
    }
}
