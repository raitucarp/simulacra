//! Publishing pictures: `<images>/<id>.webp` (dark) and `<images>/light/<id>.webp`, the manifest
//! the site reads (`{"<id>": {"height", "light", "width"}}`, one space of indentation) and the
//! dump of each dark picture.

use super::imaging::{save_webp, write};
use super::take::Taken;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The theme of the main pictures; the other's are their twins.
pub const DARK: &str = "dark";
pub const LIGHT: &str = "light";

/// One picture in the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub height: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub light: bool,
    pub width: u32,
}

/// The manifest by picture id.
pub type Manifest = BTreeMap<String, Entry>;

/// Where a picture of `theme` is published under `images`.
pub fn image_path(images: &Path, id: &str, theme: &str) -> PathBuf {
    let folder = if theme == LIGHT { images.join(LIGHT) } else { images.to_path_buf() };
    folder.join(format!("{id}.webp"))
}

/// The manifest at `path` (empty when there is none).
pub fn read_manifest(path: &Path) -> Result<Manifest, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|err| format!("{}: {err}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Manifest::new()),
        Err(err) => Err(format!("{}: {err}", path.display())),
    }
}

/// `manifest` as the site's file.
pub fn manifest_text(manifest: &Manifest) -> Result<String, String> {
    pretty(manifest)
}

/// JSON with one space of indentation and a final newline.
fn pretty(value: &impl Serialize) -> Result<String, String> {
    let mut out = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b" "));
    value.serialize(&mut serializer).map_err(|err| err.to_string())?;
    String::from_utf8(out).map(|text| text + "\n").map_err(|err| err.to_string())
}

/// Writes pictures and keeps the manifest.
pub struct Publisher {
    images: PathBuf,
    manifest: PathBuf,
    dumps: PathBuf,
    entries: Manifest,
}

impl Publisher {
    /// Publishes into `images`, adding to the manifest already at `manifest`.
    pub fn new(images: PathBuf, manifest: PathBuf, dumps: PathBuf) -> Result<Self, String> {
        let entries = read_manifest(&manifest)?;
        Ok(Self { images, manifest, dumps, entries })
    }

    pub fn add(&mut self, taken: &Taken, theme: &str) -> Result<(), String> {
        save_webp(&taken.image, &image_path(&self.images, &taken.id, theme))?;
        let (width, height) = taken.image.dimensions();
        let entry = self.entries.entry(taken.id.clone()).or_insert(Entry { height, light: false, width });
        if theme == LIGHT {
            entry.light = true;
            return Ok(());
        }
        (entry.width, entry.height) = (width, height);
        write(&dump_path(&self.dumps, &taken.id), dump_text(&taken.dump)?.as_bytes())
    }

    pub fn finish(self) -> Result<Vec<PathBuf>, String> {
        // The site's file keeps its line endings.
        let windows = std::fs::read_to_string(&self.manifest).is_ok_and(|text| text.contains("\r\n"));
        let text = manifest_text(&self.entries)?;
        let text = if windows { text.replace('\n', "\r\n") } else { text };
        write(&self.manifest, text.as_bytes())?;
        Ok(vec![self.manifest])
    }
}

/// The dump of picture `id`.
pub fn dump_path(dumps: &Path, id: &str) -> PathBuf {
    dumps.join(format!("{id}.json"))
}

/// A dump as text: one element per line, so a change reads as one changed line.
pub fn dump_text(dump: &Value) -> Result<String, String> {
    let elements = dump.get("elements").and_then(Value::as_array).cloned().unwrap_or_default();
    let lines: Vec<String> = elements.iter().map(Value::to_string).collect();
    Ok(format!("{{\"elements\": [\n{}\n], \"version\": {}}}\n", lines.join(",\n"), dump.get("version").unwrap_or(&Value::Null)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_keeps_the_site_s_format() {
        let mut manifest = Manifest::new();
        manifest.insert("b".into(), Entry { height: 2, light: true, width: 3 });
        manifest.insert("a".into(), Entry { height: 900, light: false, width: 1440 });
        let text = "{\n \"a\": {\n  \"height\": 900,\n  \"width\": 1440\n },\n \"b\": {\n  \"height\": 2,\n  \"light\": true,\n  \"width\": 3\n }\n}\n";
        assert_eq!(manifest_text(&manifest).expect("written"), text);
        assert_eq!(serde_json::from_str::<Manifest>(text).expect("read"), manifest);
        assert_eq!(image_path(Path::new("i"), "a", LIGHT), Path::new("i").join("light").join("a.webp"));
    }

    #[test]
    fn a_dump_reads_back() {
        let dump = serde_json::json!({ "elements": [{ "path": "a" }, { "path": "b" }], "version": 1 });
        let text = dump_text(&dump).expect("written");
        assert_eq!(text.lines().count(), 4);
        assert_eq!(serde_json::from_str::<Value>(&text).expect("read"), dump);
    }
}
