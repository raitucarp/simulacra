//! What a publication can be written as.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A format. Stored in releases by key: never rename one.
    FormatKey {
        Print => "print",
        Pdf => "pdf",
        Epub => "epub",
        Html => "html",
        Site => "site",
        Markdown => "markdown",
        MarkdownFolder => "markdown_folder",
        Json => "json",
        Csv => "csv",
        Text => "text",
    }
}

impl FormatKey {
    /// Whether it is written as a folder of files rather than one file.
    pub const fn is_folder(self) -> bool {
        matches!(self, Self::Site | Self::MarkdownFolder)
    }

    /// The extension of its one file (folders: none).
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Print | Self::Pdf => "pdf",
            Self::Epub => "epub",
            Self::Html => "html",
            Self::Markdown => "md",
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Text => "txt",
            Self::Site | Self::MarkdownFolder => "",
        }
    }

    /// Whether it can be published online (a site of pages).
    pub const fn is_web(self) -> bool {
        matches!(self, Self::Site | Self::Html)
    }
}
