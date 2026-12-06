//! The stylesheet of a template, shared by the HTML file, the site and the EPUB.

use super::super::template::Style;

/// The CSS of `style`.
pub(super) fn stylesheet(style: Style) -> String {
    let face = if style.serif { "Georgia, 'Times New Roman', serif" } else { "system-ui, -apple-system, 'Segoe UI', sans-serif" };
    let (accent, measure) = (style.accent, style.measure);
    format!(
        "body {{ font-family: {face}; line-height: 1.6; color: #222; background: #fff; margin: 0 auto; padding: 2rem 1.25rem; max-width: {measure}ch; }}
h1, h2, h3, h4, h5, h6 {{ color: {accent}; line-height: 1.25; }}
.title-page {{ margin-bottom: 3rem; }}
.subtitle {{ font-size: 1.25rem; font-style: italic; }}
.byline, .date, .author {{ color: #666; font-size: 0.9rem; margin-top: -0.5rem; }}
blockquote {{ border-left: 3px solid {accent}; margin: 1rem 0; padding: 0 1rem; color: #444; }}
blockquote cite {{ display: block; font-size: 0.9rem; }}
pre {{ background: #f5f5f5; padding: 0.75rem; overflow-x: auto; }}
figure {{ margin: 1rem 0; }}
figure img {{ max-width: 100%; height: auto; }}
figcaption {{ color: #666; font-size: 0.9rem; }}
a.embed {{ display: block; border: 1px solid #ddd; border-radius: 6px; padding: 0.75rem; color: {accent}; word-break: break-all; }}
.spoiler {{ background: #222; color: #222; }}
.spoiler:hover {{ color: #fff; }}
hr {{ border: 0; border-top: 1px solid {accent}; margin: 2rem 25%; }}
aside.interlude, .role-interlude {{ font-style: italic; text-align: center; margin: 2rem 0; }}
.role-epigraph {{ font-style: italic; margin-left: 30%; }}
.role-front_matter, .role-back_matter {{ font-size: 0.95rem; }}
.notes {{ font-size: 0.85rem; color: #555; border-top: 1px solid #ddd; padding-top: 0.5rem; }}
nav.contents ol {{ list-style: none; padding-left: 0; }}
nav.contents .depth-1 {{ padding-left: 1.5rem; }}
nav.contents .depth-2 {{ padding-left: 3rem; }}
nav.pager {{ display: flex; justify-content: space-between; margin-top: 3rem; }}
footer {{ margin-top: 3rem; color: #888; font-size: 0.85rem; }}
"
    )
}
