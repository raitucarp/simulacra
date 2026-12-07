use super::super::keys::*;
use super::super::{CanvasArt, ConjureArt, FormatArt, FrameArt, FramePartArt, GuideKey, LinkArt, PublishArt, RecipeArt, StudioArt, VersionArt, WorkspaceArt};
use crate::ui::assets::{template_text, EmbeddedAssets};
use std::collections::HashSet;

fn check<T: Copy>(all: &[T], path: fn(T) -> String, dir: &str) {
    let paths: HashSet<String> = all.iter().map(|k| path(*k)).collect();
    assert_eq!(paths.len(), all.len(), "duplicate keys in {dir}");
    for p in &paths {
        assert!(template_text(p).is_some(), "missing asset {p}");
    }
    let prefix = format!("{ILLUSTRATION_ROOT}/{dir}/");
    for asset in EmbeddedAssets::iter().filter(|a| a.starts_with(&prefix)) {
        assert!(paths.contains(asset.as_ref()), "{asset} has no typed key");
    }
}

#[test]
fn every_typed_key_maps_to_an_existing_asset_and_back() {
    check(StepKey::ALL, StepKey::path, "steps");
    check(ClassKey::ALL, ClassKey::path, "classes");
    check(GuidePose::ALL, GuidePose::path, "guide");
    check(EmptyKey::ALL, EmptyKey::path, "empty");
    check(SpotKey::ALL, SpotKey::path, "spot");
    check(NoticeKey::ALL, NoticeKey::path, "notice");
    check(GuideKey::ALL, GuideKey::path, "guides");
    check(RecipeArt::ALL, RecipeArt::path, "rules");
    check(CanvasArt::ALL, CanvasArt::path, "canvas");
    check(LinkArt::ALL, LinkArt::path, "canvas_links");
    check(super::super::AlchemyArt::ALL, super::super::AlchemyArt::path, "alchemy");
    check(ConjureArt::ALL, ConjureArt::path, "conjure");
    check(StudioArt::ALL, StudioArt::path, "studio");
    check(WorkspaceArt::ALL, WorkspaceArt::path, "workspaces");
    check(PublishArt::ALL, PublishArt::path, "publish");
    check(FormatArt::ALL, FormatArt::path, "publish_formats");
    check(VersionArt::ALL, VersionArt::path, "versions");
}

#[test]
fn the_frames_folder_holds_the_tool_cards_and_the_parts_and_nothing_else() {
    let paths: HashSet<String> = FrameArt::ALL.iter().map(|k| k.path()).chain(FramePartArt::ALL.iter().map(|k| k.path())).collect();
    assert_eq!(paths.len(), FrameArt::ALL.len() + FramePartArt::ALL.len(), "a card and a part share a key");
    for p in &paths {
        assert!(template_text(p).is_some(), "missing asset {p}");
    }
    for asset in EmbeddedAssets::iter().filter(|a| a.starts_with("illustrations/frames/")) {
        assert!(paths.contains(asset.as_ref()), "{asset} has no typed key");
    }
    for tool in crate::domain::frames::ToolKey::ALL {
        assert!(FrameArt::of_tool(tool.key()).is_some(), "{tool:?} has no card");
    }
}

#[test]
fn canvases_match_the_templates() {
    let pairs = [
        (StepKey::Origin.path(), StepKey::KIND),
        (ClassKey::StoicSage.path(), ClassKey::KIND),
        (GuidePose::Idle.path(), GuidePose::KIND),
        (EmptyKey::NoPosts.path(), EmptyKey::KIND),
        (SpotKey::Ideas.path(), SpotKey::KIND),
        (NoticeKey::NoKey.path(), NoticeKey::KIND),
        (GuideKey::Timeline.path(), GuideKey::KIND),
        (RecipeArt::WeeklyReview.path(), RecipeArt::KIND),
        (StudioArt::Figure.path(), StudioArt::KIND),
        (WorkspaceArt::Write.path(), WorkspaceArt::KIND),
        (PublishArt::Book.path(), PublishArt::KIND),
        (FormatArt::Epub.path(), FormatArt::KIND),
        (FrameArt::Eisenhower.path(), FrameArt::KIND),
        (FramePartArt::SlotEmpty.path(), FramePartArt::KIND),
        (VersionArt::BumpMajor.path(), VersionArt::KIND),
        (CanvasArt::ArgumentWeb.path(), CanvasArt::KIND),
        (LinkArt::Supports.path(), LinkArt::KIND),
    ];
    for (path, kind) in pairs {
        let text = template_text(&path).unwrap();
        assert_eq!(super::super::template::view_box_size(&text), Some(kind.canvas()), "{path}");
    }
}
