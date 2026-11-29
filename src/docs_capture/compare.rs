//! `--compare`: each picture against the published one, pixel by pixel, and its dump against
//! the golden dump, gathered into one report. Nothing published is changed.

use super::imaging::{difference, open, save_png, write};
use super::publish::{dump_path, image_path, LIGHT};
use super::report::{page, Comparison, Outcome};
use super::take::Taken;
use crate::devapi::uitree::diff;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Bounds may move by this many logical pixels.
const BOUNDS_TOLERANCE: f64 = 1.0;
/// Most dump differences listed per picture.
const MAX_LISTED: usize = 20;
const REPORT: &str = "report.html";

/// Compares pictures as they come in.
pub struct Comparer {
    images: PathBuf,
    dumps: PathBuf,
    folder: PathBuf,
    comparisons: Vec<Comparison>,
}

impl Comparer {
    /// Compares with what is published in `images` and `dumps`; writes into `folder`.
    pub fn new(images: PathBuf, dumps: PathBuf, folder: PathBuf) -> Self {
        Self { images, dumps, folder, comparisons: Vec::new() }
    }

    pub fn add(&mut self, taken: &Taken, theme: &str) -> Result<(), String> {
        let name = |what: &str| format!("{}-{theme}-{what}.png", taken.id);
        save_png(&taken.image, &self.folder.join(name("after")))?;
        let published = image_path(&self.images, &taken.id, theme);
        let outcome = if published.is_file() {
            let before = open(&published)?;
            let found = difference(&before, &taken.image);
            if found.is_equal() {
                Outcome::Same
            } else {
                save_png(&before, &self.folder.join(name("before")))?;
                save_png(&found.marked, &self.folder.join(name("difference")))?;
                Outcome::Changed { same_size: found.same_size, ratio: found.ratio }
            }
        } else {
            Outcome::New
        };
        let differences = if theme == LIGHT { Vec::new() } else { self.dump_differences(taken)? };
        self.comparisons.push(Comparison { id: taken.id.clone(), theme: theme.to_string(), outcome, differences });
        Ok(())
    }

    /// What changed since the golden dump (nothing when there is none).
    fn dump_differences(&self, taken: &Taken) -> Result<Vec<String>, String> {
        let path = dump_path(&self.dumps, &taken.id);
        let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Vec::new()) };
        let golden: Value = serde_json::from_str(&text).map_err(|err| format!("{}: {err}", path.display()))?;
        let found = diff(&golden, &taken.dump, &[], BOUNDS_TOLERANCE);
        let list = found["differences"].as_array().cloned().unwrap_or_default();
        let mut lines: Vec<String> = list.iter().take(MAX_LISTED).map(line).collect();
        if list.len() > MAX_LISTED {
            lines.push(format!("and {} more", list.len() - MAX_LISTED));
        }
        Ok(lines)
    }

    /// Writes the report.
    pub fn finish(self) -> Result<Vec<PathBuf>, String> {
        let path = self.folder.join(REPORT);
        write(&path, page(&self.comparisons).as_bytes())?;
        Ok(vec![path])
    }
}

/// One difference in words.
fn line(difference: &Value) -> String {
    let text = |key: &str| difference[key].as_str().unwrap_or_default().to_string();
    match text("kind").as_str() {
        "changed" => format!("{}: {} was {}, is {}", text("path"), text("field"), difference["expected"], difference["actual"]),
        kind => format!("{kind}: {}", text("path")),
    }
}

/// Where a run with `--compare` puts its report, under `review`.
pub fn folder(review: &Path) -> PathBuf {
    review.join("compare")
}
