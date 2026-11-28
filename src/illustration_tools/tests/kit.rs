//! `illustration-kit`: aspect matching, the page, job order, and filing with its ledger.

use super::helpers::Scratch;
use super::process::{Tree, PACK};
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::kit::page::relative_url;
use crate::illustration_tools::kit::{aspect_fits, downloads_since, file_as, file_in_order, flow_aspect, kit_jobs, render_page, KitJob, Ledger, PageContext};
use crate::illustration_tools::sheets::{sheet_batches, write_sheet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[test]
fn downloads_must_have_the_job_aspect() {
    assert!(aspect_fits(1024, 576, "16:9") && aspect_fits(1000, 570, "16:9"), "within 3 %");
    assert!(!aspect_fits(1024, 1024, "16:9") && aspect_fits(2048, 2048, "1:1"));
    assert!(aspect_fits(1536, 2048, "3:4") && !aspect_fits(1536, 2048, "9:16"));
    assert!(!aspect_fits(100, 100, "2:1"), "only Flow's five aspects");
    assert_eq!((flow_aspect("3:2"), flow_aspect("8:3"), flow_aspect("1:1")), ("4:3".to_string(), "16:9".to_string(), "1:1".to_string()));
}

#[test]
fn the_page_lists_pending_jobs_in_catalog_order_and_collapses_done_ones() {
    let keys = [("splash/brand", Some((160, 120))), ("empty/a", Some((240, 160))), ("empty/b", Some((240, 160))), ("portrait/accessory/none", None), ("spot/x", Some((160, 120))), ("spot/y", Some((160, 120)))];
    let tree = Tree::new("kitpage", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    for (id, entries) in sheet_batches(&catalog, None, &[]) {
        write_sheet(PACK, &id, &entries, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), true).expect("sheet");
    }
    let inbox = tree.dir("inbox").join(PACK);
    std::fs::create_dir_all(&inbox).expect("inbox");
    std::fs::write(inbox.join("spot-01.jpg"), b"x").expect("done job");
    let jobs = kit_jobs(&catalog, PACK, &tree.dir("sheets"), &tree.dir("refs-magenta"), &inbox).expect("jobs");
    let order: Vec<(&str, bool, &str)> = jobs.iter().map(|j| (j.id.as_str(), j.done, j.aspect.as_str())).collect();
    assert_eq!(order, [("splash/brand", false, "4:3"), ("empty-01", false, "16:9"), ("spot-01", true, "16:9")], "catalog order; the blank layer is not a job");
    let anchor = tree.dir("anchors").join("flat-1.jpg");
    let html = render_page(&PageContext { pack: PACK, page_dir: &tree.dir("kit"), repo: tree.tmp.path(), anchor: &anchor }, &jobs);
    assert_eq!(html.matches("<section class=\"job\"").count(), 2, "only pending jobs get a card");
    let (splash, empty) = (html.find("<code>splash/brand</code>").expect("splash card"), html.find("<code>empty-01</code>").expect("sheet card"));
    assert!(splash < empty, "pending jobs in catalog order");
    for needle in ["<code>anchor-flat.jpg</code>", "<code>ref-flat-splash_brand.png</code>", "<code>ref-flat-empty-01.png</code>", "x2 outputs", "Download → 2K Upscaled", "Aspect <b>16:9</b>", "Aspect <b>4:3</b>"] {
        assert!(html.contains(needle), "{needle}");
    }
    assert!(html.contains(r#"<img src="../sheets/empty-01.png""#), "the sheet reference is linked relative to the page");
    assert!(html.contains("No reference image yet: run <code>illustration-refs</code>"), "a single without its render says how to make it");
    assert!(html.contains("Upload <code>anchors/flat-1.jpg</code>") && html.contains("Upload <code>sheets/empty-01.png</code>"));
    assert!(html.contains("tools/illustrations/inbox/flat/splash/brand.jpg"), "the save-as name");
    assert!(html.contains("<details class=\"done\"><summary>1 done") && html.contains("<li><code>spot-01</code></li>"));
    assert!(html.contains(&crate::illustration_tools::kit::html::escape(&jobs[1].prompt)), "the prompt, escaped, in its textarea");
    assert!(!html.contains("http://") && !html.contains("https://"), "self-contained");
}

#[test]
fn urls_are_relative_to_the_page() {
    let base = Path::new("C:/repo/tools/illustrations");
    assert_eq!(relative_url(&base.join("kit"), &base.join("sheets").join("flat").join("empty-01.png")), "../sheets/flat/empty-01.png");
    assert_eq!(relative_url(&base.join("kit"), &base.join("kit").join("a.png")), "a.png");
}

/// A downloaded image of `size` saved as `name` in `dir`, modified at `at`.
fn download(dir: &Path, name: &str, (w, h): (u32, u32), at: SystemTime) -> PathBuf {
    let path = dir.join(name);
    image::RgbImage::new(w, h).save(&path).expect("download");
    std::fs::File::options().write(true).open(&path).and_then(|f| f.set_modified(at)).expect("mtime");
    path
}

fn job(id: &str, aspect: &str) -> KitJob {
    KitJob { id: id.into(), sheet: false, prompt: String::new(), reference: PathBuf::new(), aspect: aspect.into(), done: false }
}

#[test]
fn downloads_are_filed_in_order_until_one_misfits_and_never_deleted() {
    let tmp = Scratch::new("kitfile");
    let (from, inbox) = (tmp.path().join("Downloads"), tmp.path().join("inbox"));
    std::fs::create_dir_all(&from).expect("downloads");
    let start = SystemTime::now() - Duration::from_secs(3600);
    let at = |s: u64| start + Duration::from_secs(s);
    download(&from, "old.jpg", (1024, 576), start - Duration::from_secs(60));
    std::fs::write(from.join("notes.txt"), b"x").expect("other file");
    let d3 = download(&from, "c-wrong.jpg", (800, 800), at(3));
    let d1 = download(&from, "a.jpg", (1024, 576), at(1));
    let d4 = download(&from, "c-right.jpg", (1024, 768), at(4));
    let d2 = download(&from, "b.png", (512, 512), at(2));
    let mut ledger = Ledger { since: crate::illustration_tools::kit::ledger::millis(start), filed: Vec::new() };
    let found: Vec<PathBuf> = downloads_since(&from, ledger.since).into_iter().map(|d| d.path).collect();
    assert_eq!(found, [d1.clone(), d2.clone(), d3.clone(), d4.clone()], "new images only, in download order");
    let jobs = [job("empty-01", "16:9"), job("splash/brand", "1:1"), job("spot-01", "4:3")];
    let filing = file_in_order(&jobs, &downloads_since(&from, ledger.since), &inbox, &mut ledger).expect("filed");
    assert_eq!(filing.filed.iter().map(|(_, id, _)| id.as_str()).collect::<Vec<_>>(), ["empty-01", "splash/brand"]);
    assert!(filing.misfit.as_deref().is_some_and(|m| m.contains("c-wrong.jpg is 800x800") && m.contains("spot-01 needs 4:3")), "{:?}", filing.misfit);
    assert_eq!(filing.left, [d3.clone(), d4.clone()]);
    assert!(inbox.join("empty-01.jpg").is_file() && inbox.join("splash").join("brand.png").is_file() && !d1.exists());
    assert!(d3.is_file() && d4.is_file(), "nothing is deleted");
    assert_eq!((ledger.filed.len(), ledger.since), (2, crate::illustration_tools::kit::ledger::millis(at(2))));
    let ledger_path = tmp.path().join("kit").join("flat.filed.json");
    ledger.save(&ledger_path).expect("saved");
    let mut ledger = Ledger::load(&ledger_path).expect("read").expect("ledger");
    let again = downloads_since(&from, ledger.since);
    assert_eq!(again.iter().map(|d| d.path.clone()).collect::<Vec<_>>(), [d3.clone(), d4.clone()]);
    let filing = file_as(&jobs, &again, &inbox, &mut ledger, "spot-01").expect("filed as");
    assert_eq!((filing.filed.len(), filing.left.clone()), (1, vec![d3.clone()]), "--as files only the newest download");
    assert!(inbox.join("spot-01.jpg").is_file() && d3.is_file());
    assert!(file_as(&jobs, &downloads_since(&from, ledger.since), &inbox, &mut ledger, "spot-01").is_err(), "a job already in the inbox is not overwritten");
    assert!(file_as(&jobs, &[], &inbox, &mut ledger, "nope").is_err());
}

#[test]
fn the_page_starts_the_ledger_once() {
    let tmp = Scratch::new("ledger");
    let path = Ledger::path(tmp.path(), PACK);
    let first = Ledger::start(&path).expect("started");
    assert!(first.since > 0 && path.is_file());
    let mut changed = first.clone();
    changed.since += 5;
    changed.save(&path).expect("saved");
    assert_eq!(Ledger::start(&path).expect("kept").since, first.since + 5, "an existing ledger is kept");
}
