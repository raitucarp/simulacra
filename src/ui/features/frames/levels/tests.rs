//! The levels boards use the width: stairs step sideways, pyramids and icebergs widen
//! downward, consequence orders widen to the right; every band stays on the board, and every
//! levels tool has its look, its direction line and its empty line.

use super::{bands, look, Look};
use crate::domain::frames::ToolKey;
use crate::domain::frames::{Shape, READY};
use crate::i18n::Language;

const EPSILON: f32 = 1e-4;

fn levels_tools() -> impl Iterator<Item = ToolKey> {
    READY.iter().copied().filter(|tool| tool.shape() == Shape::Levels)
}

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

#[test]
fn every_band_stays_on_the_board() {
    for look in [Look::Stairs, Look::Pyramid, Look::Iceberg, Look::Spread] {
        for count in 1..=7 {
            let all = bands(look, count);
            assert_eq!(all.len(), count);
            assert!(all.iter().all(|band| band.inset >= 0.0 && band.width > 0.0 && band.inset + band.width <= 1.0 + EPSILON), "{look:?} {count}: {all:?}");
        }
    }
}

#[test]
fn no_levels_board_is_one_tall_column() {
    let stairs = bands(Look::Stairs, 7);
    assert!(stairs.windows(2).all(|pair| pair[0].inset > pair[1].inset), "the top rung sits furthest right: {stairs:?}");
    assert!(stairs[0].width < 1.0);
    for look in [Look::Pyramid, Look::Iceberg] {
        let levels = bands(look, 4);
        assert!(levels.windows(2).all(|pair| pair[0].width < pair[1].width), "{look:?} widens downward");
        assert!(levels.iter().all(|band| (band.inset * 2.0 + band.width - 1.0).abs() < EPSILON), "{look:?} is centred");
    }
    let spread = bands(Look::Spread, 3);
    assert!(spread.windows(2).all(|pair| pair[0].width < pair[1].width), "consequences spread out");
    assert!((spread.iter().map(|band| band.width).sum::<f32>() - 1.0).abs() < EPSILON, "side by side, sharing one row");
}

#[test]
fn each_levels_tool_has_its_look_and_words() {
    assert_eq!(levels_tools().count(), 5);
    assert_eq!(look(ToolKey::LadderOfInference), Look::Stairs);
    assert_eq!(look(ToolKey::AbstractionLadder), Look::Stairs);
    assert_eq!(look(ToolKey::MintoPyramid), Look::Pyramid);
    assert_eq!(look(ToolKey::Iceberg), Look::Iceberg);
    assert_eq!(look(ToolKey::SecondOrder), Look::Spread);
    for tool in levels_tools() {
        assert!(has(&format!("frames.tool.{}.flow", tool.key())) && has(&format!("frames.tool.{}.empty", tool.key())), "{tool:?}");
    }
    assert!(has("frames.tool.iceberg.waterline"));
}
