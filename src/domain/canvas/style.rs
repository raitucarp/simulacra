//! How a connection is drawn: stroke pattern, thickness, colour and how the line bends.
//! Keys and field names are persisted: never rename one.

use crate::domain::document::keyed::keyed_enum;
use crate::domain::post::Tint;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// The stroke pattern.
    #[derive(Default)]
    Dash {
        #[default]
        Solid => "solid",
        Dashed => "dashed",
        Dotted => "dotted",
    }
}

keyed_enum! {
    /// The stroke thickness.
    #[derive(Default)]
    Weight {
        Thin => "thin",
        #[default]
        Regular => "regular",
        Bold => "bold",
    }
}

keyed_enum! {
    /// How the line bends between its ends.
    #[derive(Default)]
    Routing {
        #[default]
        Curved => "curved",
        Straight => "straight",
        Elbow => "elbow",
    }
}

/// How a connection is drawn: pattern, thickness and colour (a theme tint).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LineStyle {
    pub dash: Dash,
    pub weight: Weight,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "crate::domain::post::lenient_tint")]
    pub tint: Option<Tint>,
}
