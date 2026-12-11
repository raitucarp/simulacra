//! How keys and targets read: a starter key in the reader's language with its small icon, any
//! other key as typed with a tag; a target's title, kind icon and version.

use crate::domain::data::history::SemVer;
use crate::domain::post::properties::starter_key;
use crate::domain::views::rapid_log::one_line;
use crate::domain::Post;
use crate::ui::icons::LucideIcon;
use rust_i18n::t;

/// The small icon of a key: one per starter key, a tag for every other.
pub fn key_icon(key: &str) -> LucideIcon {
    match starter_key(key).map(|starter| starter.slug) {
        Some("source") => LucideIcon::BookOpen,
        Some("evidence") => LucideIcon::FlaskConical,
        Some("counterargument") => LucideIcon::Swords,
        Some("example") => LucideIcon::Lightbulb,
        Some("inspired_by") => LucideIcon::Lightbulb,
        Some("answers") => LucideIcon::MessageSquareReply,
        Some("next") => LucideIcon::ArrowRight,
        Some("previous") => LucideIcon::ArrowLeft,
        Some("part_of") => LucideIcon::Puzzle,
        Some("see_also") => LucideIcon::Eye,
        _ => LucideIcon::Tag,
    }
}

/// The key as the reader sees it: a starter key in their language, any other as typed.
pub fn key_label(key: &str) -> String {
    match starter_key(key) {
        Some(starter) => {
            let key = format!("properties.key.{}", starter.slug);
            t!(key.as_str()).to_string()
        }
        None => key.to_string(),
    }
}

/// The icon of a post's kind (a question, a feeling, a rule…), from its stable key.
pub fn kind_icon(post: &Post) -> LucideIcon {
    match post.kind.key() {
        "feeling" => LucideIcon::Heart,
        "question" => LucideIcon::HelpCircle,
        "rule" => LucideIcon::Zap,
        "frame" => LucideIcon::LayoutGrid,
        _ if post.reply_to_id.is_some() => LucideIcon::MessageSquareReply,
        _ => LucideIcon::MessageSquare,
    }
}

/// A target's live title: its opening words on one line, the placeholder for a locked one.
pub fn target_title(target: Option<&Post>) -> String {
    match target {
        None => t!("properties.missing_target").to_string(),
        Some(post) if post.is_locked() => t!("properties.locked_target").to_string(),
        Some(post) => one_line(post),
    }
}

/// The version badge of a pinned property (`v1.2.0`).
pub fn version_badge(version: SemVer) -> String {
    format!("v{version}")
}
