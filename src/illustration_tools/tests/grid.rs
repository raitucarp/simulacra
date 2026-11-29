//! `grid::regions`: cells follow the generated sheet's own gaps, not the reference spacing.

use super::helpers::{ellipse, render_svg};
use crate::illustration_tools::grid::{gaps, regions, snap, widest};
use crate::illustration_tools::imaging::checks::alpha_of;
use crate::illustration_tools::sheets::SheetCell;
use image::GrayImage;

/// The reference: 4:3 cells in a 3×3 grid centred in a square sheet (a band of it).
fn layout_3x3_band(count: usize) -> Vec<SheetCell> {
    let (size, cw, ch, gutter) = (900, 260, 195, 30);
    let (ox, oy) = ((size - (3 * cw + 2 * gutter)) / 2, (size - (3 * ch + 2 * gutter)) / 2);
    (0..count)
        .map(|i| {
            let (row, col) = (i / 3, i % 3);
            let bbox = [ox + col as i64 * (cw + gutter), oy + row as i64 * (ch + gutter), cw, ch];
            SheetCell { row, col, bbox, slot: bbox, key: format!("k{i}") }
        })
        .collect()
}

#[test]
fn a_grid_spread_over_the_canvas_is_found() {
    let cells = layout_3x3_band(8);
    let mut body = String::new();
    let mut centres = Vec::new();
    for i in 0..8 {
        let (row, col) = (i / 3, i % 3);
        let cx = if row == 2 { 300 + col * 300 } else { 150 + col * 300 }; // the short last row is centred
        let (cx, cy) = (cx as f64, (150 + row * 300) as f64);
        centres.push((format!("k{i}"), cx, cy));
        body += &ellipse((cx - 110.0, cy - 120.0, cx + 110.0, cy + 120.0), "white"); // taller than the reference cell
        body += &ellipse((cx + 112.0, cy - 135.0, cx + 128.0, cy - 120.0), "white"); // a sparkle beside it
    }
    let alpha = alpha_of(&render_svg(&format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="900">{body}</svg>"#)));
    let found = regions(&alpha, &cells, 3, (1.0, 1.0));
    for (key, cx, cy) in centres {
        let [x0, y0, x1, y1] = found[&key].map(f64::from);
        assert!(x0 < cx - 110.0 && cx + 128.0 < x1, "{key} x {:?}", found[&key]);
        assert!(y0 < cy - 135.0 && cy + 120.0 < y1, "{key} y {:?}", found[&key]);
    }
}

#[test]
fn without_gaps_the_reference_boundaries_stay() {
    let cells = layout_3x3_band(9);
    let found = regions(&GrayImage::from_pixel(900, 900, image::Luma([255])), &cells, 3, (1.0, 1.0));
    assert_eq!(found.len(), 9);
    assert_eq!(found["k0"][0], 0);
    assert_eq!(found["k8"][2], 900);
    assert_eq!(found["k4"], [295, 293, 605, 607], "the reference midpoints, mapped onto the content");
}

#[test]
fn gaps_snap_and_widest() {
    let values = [9, 0, 0, 9, 9, 0, 0, 0, 0, 9, 0];
    assert_eq!(gaps(&values), [(1, 3), (5, 9), (10, 11)]);
    assert_eq!(snap(4.0, &values, 10.0), 7, "the wider gap wins when both are in reach");
    assert_eq!(snap(4.0, &values, 2.5), 2, "only the near gap is in reach");
    assert_eq!(snap(4.0, &[9, 9, 9], 5.0), 4, "no gap: the expected boundary");
    assert_eq!(widest(&values, 1), [7]);
    assert_eq!(widest(&values, 2), [2, 7], "left to right; margins are not boundaries");
}
