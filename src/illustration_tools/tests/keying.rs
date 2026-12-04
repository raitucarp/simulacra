//! Keying the magenta backdrop out, fitting to the canvas and the image checks.

use super::helpers::{as_jpeg, cream_and_coral, reference_disc, subject_on, CREAM, MAGENTA, OFF_MAGENTA};
use crate::illustration_tools::imaging::edges::SPILL_ALLOWANCE;
use crate::illustration_tools::imaging::fit::TRIM_FILL;
use crate::illustration_tools::imaging::register::MAX_SCALE;
use crate::illustration_tools::imaging::pixels::filled;
use crate::illustration_tools::imaging::{alpha_box_iou, alpha_coverage, alpha_iou, components, corners_clear, estimate_background, fit, key_rgb, magenta_share, register, significant, subject_bbox};
use image::{RgbImage, RgbaImage};

fn magentaness(p: &image::Rgba<u8>) -> i32 {
    i32::from(p[0].min(p[2])) - i32::from(p[1])
}

fn check_keyed(background: [u8; 3]) {
    let keyed = key_rgb(&subject_on(background, (800, 600), true, None), None);
    let (w, h) = keyed.dimensions();
    assert_eq!(keyed.get_pixel(3, 3)[3], 0, "background corners become transparent");
    assert_eq!(keyed.get_pixel(w / 2, h / 2).0, [140, 60, 190, 255], "an interior purple stays opaque and untouched");
    let shadow = keyed.get_pixel(w / 2, h * 76 / 100);
    assert!(shadow[3] > 0 && shadow[3] < 200 && shadow[0].max(shadow[1]).max(shadow[2]) < 40, "a cast shadow becomes translucent black, not magenta: {shadow:?}");
    assert_eq!(magenta_share(&keyed), 0.0);
    let edge: Vec<&image::Rgba<u8>> = (0..h).step_by(7).flat_map(|y| (0..w).step_by(3).map(move |x| (x, y))).map(|(x, y)| keyed.get_pixel(x, y)).filter(|p| p[3] > 16 && p[3] < 240).collect();
    assert!(!edge.is_empty(), "anti-aliased edges keep partial alpha");
    let fringe: Vec<_> = edge.iter().filter(|p| magentaness(p) > 40 && !(p[0] < 170 && p[2] > 150)).collect();
    assert!(fringe.len() * 50 < edge.len(), "magenta fringe on edges: {:?}", &fringe[..fringe.len().min(5)]);
}

#[test]
fn pure_magenta_keys_out() {
    check_keyed(MAGENTA);
}

#[test]
fn a_drifted_magenta_is_estimated_from_the_border() {
    assert_eq!(estimate_background(&subject_on(OFF_MAGENTA, (800, 600), true, None)), OFF_MAGENTA);
    check_keyed(OFF_MAGENTA);
}

#[test]
fn a_flow_jpeg_keys_without_a_pink_fringe() {
    // Flow serves 4:2:0 JPEG: chroma subsampling smears magenta into the subject's edge.
    let keyed = key_rgb(&as_jpeg(&cream_and_coral((1024, 1024)), 85), None);
    let (w, h) = keyed.dimensions();
    let mut edge = Vec::new();
    for y in (0..h).step_by(2) {
        for x in 1..w - 1 {
            let a = keyed.get_pixel(x, y)[3];
            if a > 25 && (a < 255 || keyed.get_pixel(x - 1, y)[3] < 255 || keyed.get_pixel(x + 1, y)[3] < 255) {
                edge.push(*keyed.get_pixel(x, y));
            }
        }
    }
    assert!(edge.len() > 500, "the shapes have anti-aliased edges");
    let pink: Vec<_> = edge.iter().filter(|p| magentaness(p) > SPILL_ALLOWANCE as i32 + 2).collect();
    assert!(pink.is_empty(), "no edge pixel keeps a magenta cast: {:?}", &pink[..pink.len().min(5)]);
    assert_eq!(magenta_share(&keyed), 0.0);
    assert_eq!(keyed.get_pixel(5, 5)[3], 0);
    let row = h * 46 / 100;
    let cream_edge: Vec<_> = (w * 18 / 100..w * 24 / 100).map(|x| keyed.get_pixel(x, row)).filter(|p| p[3] > 25).collect();
    assert!(!cream_edge.is_empty());
    for p in cream_edge {
        let off = (0..3).map(|c| (i32::from(p[c]) - i32::from(CREAM[c])).abs()).max().unwrap_or(0);
        assert!(off < 24, "the cream edge keeps its colour: {p:?}");
    }
}

#[test]
fn an_image_without_a_magenta_border_assumes_pure_magenta() {
    assert_eq!(estimate_background(&RgbImage::from_pixel(40, 40, image::Rgb([10, 200, 10]))), MAGENTA);
}

/// A transparent image with one green box.
fn keyed_box((w, h): (u32, u32), [x0, y0, x1, y1]: [u32; 4]) -> RgbaImage {
    let mut image = RgbaImage::new(w, h);
    for y in y0..=y1 {
        for x in x0..=x1 {
            image.put_pixel(x, y, image::Rgba([10, 200, 90, 255]));
        }
    }
    image
}

#[test]
fn trim_pads_to_the_canvas_aspect_with_the_subject_centred() {
    let fitted = fit(&keyed_box((400, 300), [50, 100, 150, 150]), "trim", [160, 120], [320, 240]).expect("fitted");
    assert_eq!(fitted.dimensions(), (320, 240));
    let [x0, y0, x1, y1] = subject_bbox(&fitted).expect("subject").map(f64::from);
    assert!(((x1 - x0) / 320.0 - TRIM_FILL).abs() < 0.03, "a wide subject fills 80 % of the width");
    assert!(((x0 + x1) / 2.0 - 160.0).abs() <= 2.0 && ((y0 + y1) / 2.0 - 120.0).abs() <= 2.0);
    assert!(corners_clear(&fitted));
}

#[test]
fn tall_subjects_are_limited_by_height() {
    let fitted = fit(&keyed_box((400, 300), [10, 10, 40, 290]), "trim", [160, 120], [320, 240]).expect("fitted");
    let [_, y0, _, y1] = subject_bbox(&fitted).expect("subject").map(f64::from);
    assert!(((y1 - y0) / 240.0 - TRIM_FILL).abs() < 0.03);
}

#[test]
fn canvas_fit_keeps_the_layout() {
    let fitted = fit(&keyed_box((1000, 1000), [100, 200, 300, 400]), "canvas", [256, 256], [512, 512]).expect("fitted");
    assert_eq!(fitted.dimensions(), (512, 512));
    assert_eq!(subject_bbox(&fitted).expect("subject")[..2], [51, 102], "nothing is trimmed or moved");
    let wide = fit(&keyed_box((1100, 1000), [50, 100, 150, 150]), "canvas", [256, 256], [512, 512]).expect("fitted");
    assert_eq!(wide.dimensions(), (512, 512), "a slightly wider download is centre-cropped");
}

#[test]
fn an_empty_image_cannot_be_trimmed() {
    assert!(fit(&RgbaImage::new(50, 50), "trim", [160, 120], [320, 240]).is_err());
}

#[test]
fn components_find_subjects_and_ignore_specks() {
    let mut image = RgbaImage::new(300, 200);
    for (x, y) in (0..300).flat_map(|x| (0..200).map(move |y| (x, y))) {
        let inside = |cx: f64, cy: f64| (f64::from(x) - cx).hypot(f64::from(y) - cy) <= 50.0;
        if inside(70.0, 70.0) || inside(220.0, 90.0) || (x, y) == (290, 190) {
            image.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
        }
    }
    let parts = components(&image);
    let found = significant(&parts);
    assert_eq!(found.len(), 2);
    assert!(!found[0].touches);
}

#[test]
fn iou_of_aligned_and_moved_layers() {
    let reference = reference_disc((512, 512), (0.5, 0.45), 0.28);
    assert!(alpha_iou(&reference, &reference) > 0.99);
    let moved = reference_disc((512, 512), (0.62, 0.45), 0.28);
    assert!(alpha_iou(&moved, &reference) < 0.7);
}

#[test]
fn box_iou_keeps_a_redrawn_detail_in_place_and_rejects_a_moved_one() {
    let filled = reference_disc((512, 512), (0.5, 0.45), 0.10);
    let mut ring = filled.clone();
    let inner = reference_disc((512, 512), (0.5, 0.45), 0.08);
    ring.pixels_mut().zip(inner.pixels()).filter(|(_, hole)| hole[3] > 0).for_each(|(p, _)| p[3] = 0);
    assert!(alpha_iou(&ring, &filled) < 0.6, "a thin outline overlaps the filled shape little");
    assert!(alpha_box_iou(&ring, &filled) > 0.9, "but sits in the same box");
    let moved = reference_disc((512, 512), (0.62, 0.45), 0.10);
    assert!(alpha_box_iou(&moved, &filled) < 0.6);
    assert_eq!(alpha_box_iou(&image::RgbaImage::new(8, 8), &filled), 0.0, "an empty layer never passes");
}

#[test]
fn a_translucent_layer_is_measured_by_its_own_strength() {
    let mut faint = reference_disc((256, 256), (0.5, 0.5), 0.3);
    faint.pixels_mut().for_each(|p| p[3] = p[3].min(90));
    let solid = reference_disc((256, 256), (0.5, 0.5), 0.3);
    assert!(alpha_iou(&solid, &faint) > 0.9, "a finish at 35 % opacity still has its shape");
}

#[test]
fn coverage_and_magenta_share() {
    let image = filled(10, 10, [255, 0, 255, 255]);
    assert_eq!(magenta_share(&image), 1.0);
    assert_eq!(alpha_coverage(&image), 1.0);
}

#[test]
fn a_layer_drawn_too_big_or_off_centre_is_moved_onto_its_reference() {
    let reference = reference_disc((512, 512), (0.5, 0.40), 0.06);
    let drawn = reference_disc((512, 512), (0.48, 0.42), 0.15);
    assert!(alpha_box_iou(&drawn, &reference) < 0.3, "as drawn, it fails the check");
    let moved = register(&drawn, &reference).expect("both have a shape");
    assert_eq!(moved.dimensions(), (512, 512));
    assert!(alpha_box_iou(&moved, &reference) > 0.9, "moved, it sits in the reference's box");
    assert!(alpha_iou(&moved, &reference) > 0.8, "and keeps its own shape");
}

#[test]
fn a_different_drawing_or_an_empty_layer_is_not_moved() {
    let reference = reference_disc((512, 512), (0.5, 0.5), 0.02);
    let huge = reference_disc((512, 512), (0.5, 0.5), 0.45);
    assert!(register(&huge, &reference).is_none(), "scaled more than {MAX_SCALE}x is another drawing");
    assert!(register(&RgbaImage::new(512, 512), &reference).is_none());
    assert!(register(&reference, &RgbaImage::new(512, 512)).is_none());
}
