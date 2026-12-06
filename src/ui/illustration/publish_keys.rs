//! The pictures of publications: the place and each template card, and each format.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use crate::domain::publish::{FormatKey, TemplateKey};

art_keys! {
    /// The Publications place and its template cards.
    PublishArt in "publish" as TraitCard {
        Place => "place", Essay => "essay", Zine => "zine", Book => "book", Newsletter => "newsletter",
        ThreadDigest => "thread_digest", Anthology => "anthology",
    }
}

art_keys! {
    /// The picture of each format a publication can be written as.
    FormatArt in "publish_formats" as TraitCard {
        Print => "print", Pdf => "pdf", Epub => "epub", Html => "html", Site => "site", Markdown => "markdown",
        MarkdownFolder => "markdown_folder", Json => "json", Csv => "csv", Text => "text",
    }
}

impl PublishArt {
    /// The card of template `key`.
    pub const fn of_template(key: TemplateKey) -> Self {
        match key {
            TemplateKey::Essay => Self::Essay,
            TemplateKey::Zine => Self::Zine,
            TemplateKey::Book => Self::Book,
            TemplateKey::Newsletter => Self::Newsletter,
            TemplateKey::ThreadDigest => Self::ThreadDigest,
            TemplateKey::Anthology => Self::Anthology,
        }
    }
}

impl FormatArt {
    /// The picture of format `key`.
    pub const fn of(key: FormatKey) -> Self {
        match key {
            FormatKey::Print => Self::Print,
            FormatKey::Pdf => Self::Pdf,
            FormatKey::Epub => Self::Epub,
            FormatKey::Html => Self::Html,
            FormatKey::Site => Self::Site,
            FormatKey::Markdown => Self::Markdown,
            FormatKey::MarkdownFolder => Self::MarkdownFolder,
            FormatKey::Json => Self::Json,
            FormatKey::Csv => Self::Csv,
            FormatKey::Text => Self::Text,
        }
    }
}
