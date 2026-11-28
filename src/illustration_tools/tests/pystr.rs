//! The Python string and number semantics the ids, prompts and boxes depend on, plus the
//! Pillow-compatible resampling and blur building blocks.

use crate::illustration_tools::args::Args;
use crate::illustration_tools::imaging::blur::{gaussian_blur, min_filter};
use crate::illustration_tools::imaging::resample::{resize_raw, Filter};
use crate::illustration_tools::keys::{aspect_label, is_blank, stored_size, tint_role, view_box};
use crate::illustration_tools::pystr::{capitalize_first, round, rstrip_chars, splitlines, strip, title};
use image::GrayImage;

#[test]
fn python_string_semantics() {
    assert_eq!(splitlines("a\r\nb\rc\n\nd\n"), ["a", "b", "c", "", "d"]);
    assert!(splitlines("").is_empty());
    assert_eq!(strip("\u{1f} x \u{a0}"), "x");
    assert_eq!(rstrip_chars("ends. ", ". "), "ends");
    assert_eq!((title("clay3d"), title("my pack")), ("Clay3D".to_string(), "My Pack".to_string()));
    assert_eq!(capitalize_first("ßa"), "SSa");
    assert_eq!((round(0.5), round(1.5), round(2.5), round(-0.5)), (0, 2, 2, 0), "ties to even");
}

#[test]
fn template_facts() {
    assert_eq!(view_box(r#"<svg viewBox="0 0 159.6 120.4">"#), Some([160, 120]));
    assert_eq!(view_box(r#"<svg viewBox="0,0,256,256">"#), Some([256, 256]));
    assert!(is_blank(r#"<svg viewBox="0 0 1 1"><linearGradient/></svg>"#));
    assert!(!is_blank(r#"<svg viewBox="0 0 1 1"><polyline points="0 0"/></svg>"#));
    assert_eq!((stored_size([160, 120], false), stored_size([600, 200], false), stored_size([256, 256], true)), ([320, 240], [1024, 341], [512, 512]));
    assert_eq!((aspect_label([240, 160]), aspect_label([64, 64])), ("3:2".to_string(), "1:1".to_string()));
    assert_eq!((tint_role("portrait/face/round"), tint_role("forms/object/body/tin_can"), tint_role("forms/shared/markings/dots"), tint_role("spot/x")), ("skin", "primary+secondary", "secondary", "none"));
}

#[test]
fn resampling_and_filters() {
    let data: Vec<u8> = (0..8).map(|i| i * 30).collect();
    assert_eq!(resize_raw(&data, (8, 1), 1, (4, 1), Filter::Box), [15, 75, 135, 195], "box averages pairs (rounded)");
    assert_eq!(resize_raw(&data, (8, 1), 1, (1, 1), Filter::Box), [105]);
    assert_eq!(resize_raw(&data, (8, 1), 1, (8, 1), Filter::Lanczos), data, "same size: unchanged");
    let flat = vec![77u8; 30 * 20];
    assert_eq!(gaussian_blur(&flat, (30, 20), 1, 3.0), flat, "a flat image stays flat");
    let mut dot = GrayImage::from_pixel(9, 9, image::Luma([255]));
    dot.put_pixel(4, 4, image::Luma([0]));
    let eroded = min_filter(&dot, 5);
    assert_eq!((eroded.get_pixel(2, 2)[0], eroded.get_pixel(1, 1)[0], eroded.get_pixel(4, 7)[0]), (0, 255, 255));
    let args = Args::parse(["flat", "--key", "a/b", "--key=c/d", "--all"].map(String::from), &["all"], &["key"]).expect("args");
    assert_eq!((args.positional.clone(), args.values("key"), args.has("all")), (vec!["flat".to_string()], vec!["a/b".to_string(), "c/d".to_string()], true));
    assert!(Args::parse(["--nope".to_string()], &[], &[]).is_err());
}
