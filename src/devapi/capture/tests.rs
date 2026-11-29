use super::*;
use serde_json::json;

const RECT: LogicalRect = LogicalRect { x: 10.0, y: 20.0, width: 30.0, height: 5.0 };

#[test]
fn the_crop_is_the_logical_rect_times_the_scale_factor() {
    assert_eq!(device_rect(RECT, 0.0, 1.0, 100, 100), Some(PixelRect { x: 10, y: 20, width: 30, height: 5 }));
    assert_eq!(device_rect(RECT, 0.0, 1.5, 200, 200), Some(PixelRect { x: 15, y: 30, width: 45, height: 8 }));
}

#[test]
fn padding_grows_the_crop_and_the_frame_clamps_it() {
    assert_eq!(device_rect(RECT, 4.0, 2.0, 1000, 1000), Some(PixelRect { x: 12, y: 32, width: 76, height: 26 }));
    assert_eq!(device_rect(RECT, 50.0, 1.0, 60, 40), Some(PixelRect { x: 0, y: 0, width: 60, height: 40 }));
    assert_eq!(device_rect(LogicalRect { x: 500.0, ..RECT }, 0.0, 1.0, 100, 100), None);
}

#[test]
fn a_png_round_trips_and_its_hash_is_stable() {
    let mut image = RgbaImage::new(4, 3);
    image.put_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
    let capture = Capture { image, crop: Some(PixelRect { x: 1, y: 1, width: 2, height: 2 }), meta: json!({}) };
    let png = encode_png(&cropped(&capture)).expect("encodes");
    let decoded = image::load_from_memory(&png).expect("decodes").to_rgba8();
    assert_eq!(decoded.dimensions(), (2, 2));
    assert_eq!(decoded.get_pixel(0, 0), &image::Rgba([255, 0, 0, 255]));
    assert_eq!(sha256_hex(&png), sha256_hex(&png.clone()));
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn pixel_fingerprints_change_with_the_pixels() {
    let a = RgbaImage::new(2, 2);
    let mut b = a.clone();
    assert_eq!(pixel_fingerprint(&a), pixel_fingerprint(&b));
    b.put_pixel(0, 0, image::Rgba([1, 0, 0, 0]));
    assert_ne!(pixel_fingerprint(&a), pixel_fingerprint(&b));
}
