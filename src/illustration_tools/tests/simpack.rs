//! `illustration-simpack`: the archive holds exactly `pack.json` and the coverage files, is
//! verified, reproducible, and reads back through the app's own `read_simpack`.

use super::helpers::Scratch;
use crate::domain::packs::sha256_hex;
use crate::illustration_tools::imaging::encode_webp;
use crate::illustration_tools::packfile::{pack_meta, MetaOverrides, PackDir};
use crate::illustration_tools::paths;
use crate::illustration_tools::simpack::build;
use crate::packs::read_simpack;
use image::RgbaImage;
use std::io::Read;

/// A processed `cozy` pack of two keys under `tmp`.
fn cozy(tmp: &Scratch) -> std::path::PathBuf {
    let src = tmp.path().join("cozy");
    let meta = pack_meta("cozy", &MetaOverrides::default(), &paths::packs_file()).expect("meta");
    let mut pack = PackDir::open(&src, "cozy", &meta).expect("pack");
    let mut image = RgbaImage::new(64, 48);
    for (x, y) in (10..50).flat_map(|x| (10..40).map(move |y| (x, y))) {
        image.put_pixel(x, y, image::Rgba([200, 100, 50, 255]));
    }
    let data = encode_webp(&image).expect("webp");
    pack.put("spot/ideas", &data, [64, 48]).expect("put");
    pack.put("empty/no_posts", &data, [64, 48]).expect("put");
    pack.save().expect("saved");
    src
}

#[test]
fn archive_contents_checksum_and_round_trip() {
    let tmp = Scratch::new("simpack");
    let src = cozy(&tmp);
    let out = tmp.path().join("dist").join("cozy.simpack");
    let entry = build(&src, &out).expect("archive");
    let bytes = std::fs::read(&out).expect("archive bytes");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.clone())).expect("zip");
    let mut names = Vec::new();
    for index in 0..zip.len() {
        let mut file = zip.by_index(index).expect("entry");
        assert_eq!(file.compression(), zip::CompressionMethod::Deflated);
        names.push(file.name().expect("entry name").into_owned());
        file.read_to_end(&mut Vec::new()).expect("readable");
    }
    names.sort();
    assert_eq!(names, ["empty/no_posts.webp", "pack.json", "spot/ideas.webp"]);
    let pack = read_simpack(&bytes).expect("the app accepts it");
    assert_eq!(pack.manifest.coverage.len(), 2);
    assert_eq!(entry.sha256, sha256_hex(&bytes));
    assert_eq!(entry.bytes, bytes.len() as u64);
    assert_eq!((entry.id.as_str(), entry.version.as_str(), entry.name.as_str()), ("cozy", "1.0.0", "Cozy"));
    let again = build(&src, &tmp.path().join("dist").join("again.simpack")).expect("again");
    assert_eq!(again.sha256, entry.sha256, "archives are reproducible");
}

#[test]
fn a_tampered_file_is_refused() {
    let tmp = Scratch::new("tampered");
    let src = cozy(&tmp);
    std::fs::write(src.join("spot").join("ideas.webp"), b"not the same").expect("tamper");
    let err = build(&src, &tmp.path().join("x.simpack")).expect_err("refused");
    assert!(err.contains("spot/ideas"), "{err}");
}

#[test]
fn classic_is_reserved_and_ids_are_plain() {
    let packs = paths::packs_file();
    assert!(pack_meta("classic", &MetaOverrides::default(), &packs).is_err());
    assert!(pack_meta("Bad Id", &MetaOverrides::default(), &packs).is_err());
    let unknown = pack_meta("my_pack3d", &MetaOverrides::default(), &packs).expect("meta");
    assert_eq!((unknown.name.as_str(), unknown.version.as_str(), unknown.style.as_str()), ("My Pack3D", "1.0.0", "my_pack3d"));
}
