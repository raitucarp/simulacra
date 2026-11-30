use super::{changed_area, cropped, decode, difference, Area};
use crate::illustration_tools::imaging::encode_webp_lossless;
use image::{Rgba, RgbaImage};

const GREY: Rgba<u8> = Rgba([120, 120, 120, 255]);

fn canvas() -> RgbaImage {
    RgbaImage::from_fn(120, 80, |x, _| if x % 2 == 0 { GREY } else { Rgba([60, 70, 80, 255]) })
}

/// `canvas` with a white box, dimmed by `scale` elsewhere.
fn with_box(scale: f32) -> RgbaImage {
    let mut image = canvas();
    image.enumerate_pixels_mut().for_each(|(x, y, pixel)| {
        let inside = (30..60).contains(&x) && (20..40).contains(&y);
        *pixel = if inside { Rgba([250, 250, 250, 255]) } else { Rgba([0, 1, 2].map(|i| (f32::from(pixel.0[i]) * scale) as u8).into_iter().chain([255]).collect::<Vec<u8>>().try_into().unwrap_or([0; 4])) };
    });
    image
}

#[test]
fn the_change_is_found_with_and_without_a_scrim() {
    let expected = Area { x: 26, y: 16, width: 38, height: 28 };
    assert_eq!(changed_area(&canvas(), &with_box(1.0), 4), Some(expected));
    assert_eq!(changed_area(&canvas(), &with_box(0.5), 4), Some(expected), "a scrim is not a change");
    assert_eq!(changed_area(&canvas(), &canvas(), 4), None);
    assert_eq!(changed_area(&canvas(), &RgbaImage::new(3, 3), 4), None);
    assert_eq!(cropped(&canvas(), expected).dimensions(), (38, 28));
}

#[test]
fn differences_are_counted_and_marked() {
    assert!(difference(&canvas(), &canvas()).is_equal());
    let found = difference(&canvas(), &with_box(1.0));
    assert_eq!((found.same_size, found.pixels), (true, 30 * 20));
    assert!((found.ratio - 600.0 / 9600.0).abs() < 1e-9);
    assert_ne!(found.marked.get_pixel(40, 30), found.marked.get_pixel(5, 5));
    assert!(!difference(&canvas(), &RgbaImage::new(2, 2)).same_size);
}

#[test]
fn webp_keeps_every_pixel() {
    let image = with_box(0.8);
    assert_eq!(decode(&encode_webp_lossless(&image).expect("encoded")).expect("decoded"), image);
}
