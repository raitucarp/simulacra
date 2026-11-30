//! Where a link of a page leads.

use super::library::Library;

/// Root the site serves the docs under.
const DOCS_ROOT: &str = "/docs";
const WEB_SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];
const PAGE_EXT: &str = ".mdx";

/// A link's target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// A page of the bundle, at `anchor` when it names one.
    Page { slug: String, anchor: Option<String> },
    /// Anything the system browser opens.
    External(String),
    /// A page the bundle does not have.
    Missing(String),
}

/// Where `href`, written on page `from`, leads.
pub fn resolve(library: &Library, from: &str, href: &str) -> LinkTarget {
    if WEB_SCHEMES.iter().any(|scheme| href.starts_with(scheme)) {
        return LinkTarget::External(href.to_string());
    }
    let (path, anchor) = href.split_once('#').unwrap_or((href, ""));
    let anchor = (!anchor.is_empty()).then(|| anchor.to_string());
    let slug = match path.strip_prefix(DOCS_ROOT) {
        _ if path.is_empty() => from.to_string(),
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest.trim_matches('/').to_string(),
        _ => relative(library, from, path),
    };
    match library.meta(&slug) {
        Some(_) => LinkTarget::Page { slug, anchor },
        None => LinkTarget::Missing(href.to_string()),
    }
}

/// The slug of `path`, written relative to page `from`'s folder.
fn relative(library: &Library, from: &str, path: &str) -> String {
    let in_folder = library.meta(from).is_some_and(|meta| meta.is_folder);
    let mut parts: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    if !in_folder {
        parts.pop();
    }
    for part in path.trim_end_matches(PAGE_EXT).split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    parts.join("/")
}
