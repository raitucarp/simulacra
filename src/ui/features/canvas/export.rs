//! The canvas as a picture: a vector image of the whole board (groups, connections with
//! their arrowheads, and each card with its title) in the current theme's colours, ready
//! to save beside the user's other files.

use super::events::CardInfo;
use super::link_geometry::{anchor, arrow_head, resolve, route, Pt};
use crate::domain::canvas::{BoardRect, CanvasSpec, Connection, Direction};
use crate::domain::PostId;
use crate::theme::{tint_colors, ThemeTokens};
use gpui_kit::Rgba;
use std::collections::HashMap;
use std::fmt::Write;

/// Board units kept around the content.
const MARGIN: i32 = 40;
/// Characters of a title shown on a card.
const TITLE_CHARS: usize = 48;
/// Size of an exported arrowhead and the text, in board units.
const ARROW: f32 = 10.0;
const TEXT: i32 = 14;
const CORNER: i32 = 8;

/// `colour` as an SVG colour.
fn paint(colour: Rgba) -> String {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("rgb({},{},{})", channel(colour.r), channel(colour.g), channel(colour.b))
}

/// `text` safe inside an SVG element.
pub(super) fn escape(text: &str) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
        out
    })
}

fn shown(title: &str) -> String {
    let mut text: String = title.chars().take(TITLE_CHARS).collect();
    if title.chars().count() > TITLE_CHARS {
        text.push('…');
    }
    escape(&text)
}

fn tuple(rect: &BoardRect) -> (f32, f32, f32, f32) {
    (rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32)
}

/// The board path of a connection.
fn path(spec: &CanvasSpec, link: &Connection) -> Option<Vec<Pt>> {
    let (a, b) = (spec.item(&link.from.post)?.rect(), spec.item(&link.to.post)?.rect());
    let (side_a, side_b) = (resolve(link.from.side, &a, &b), resolve(link.to.side, &b, &a));
    Some(route(anchor(tuple(&a), side_a), side_a, anchor(tuple(&b), side_b), side_b, link.routing))
}

fn write_link(out: &mut String, spec: &CanvasSpec, link: &Connection, theme: &ThemeTokens) {
    let Some(points) = path(spec, link) else { return };
    let colour = paint(link.style.tint.map_or(theme.text_muted, |tint| tint_colors(tint, theme).border));
    let line: Vec<String> = points.iter().map(|(x, y)| format!("{x:.1},{y:.1}")).collect();
    let _ = write!(out, r#"<polyline points="{}" fill="none" stroke="{colour}" stroke-width="2"/>"#, line.join(" "));
    let mut heads = Vec::new();
    if link.direction != Direction::None {
        heads.extend(arrow_head(&points, ARROW));
    }
    if link.direction == Direction::Both {
        heads.extend(arrow_head(&points.iter().rev().copied().collect::<Vec<_>>(), ARROW));
    }
    for head in heads {
        let corners: Vec<String> = head.iter().map(|(x, y)| format!("{x:.1},{y:.1}")).collect();
        let _ = write!(out, r#"<polygon points="{}" fill="{colour}"/>"#, corners.join(" "));
    }
}

/// The whole board as a vector image.
pub fn board_svg(spec: &CanvasSpec, cards: &HashMap<PostId, CardInfo>, links: &[Connection], theme: &ThemeTokens) -> String {
    let bounds = spec.bounds().unwrap_or(BoardRect::new(0, 0, 0, 0)).inflated(MARGIN);
    let (text, muted, border) = (paint(theme.text_primary), paint(theme.text_muted), paint(theme.border));
    let mut out = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="{}" height="{}" font-family="sans-serif">"#, bounds.x, bounds.y, bounds.w, bounds.h, bounds.w, bounds.h);
    let _ = write!(out, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, bounds.x, bounds.y, bounds.w, bounds.h, paint(theme.bg_app));
    for group in &spec.groups {
        let colours = group.tint.map(|tint| tint_colors(tint, theme));
        let (fill, stroke) = colours.map_or((paint(theme.bg_card), border.clone()), |c| (paint(c.background), paint(c.border)));
        let r = &group.rect;
        let _ = write!(out, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{CORNER}" fill="{fill}" stroke="{stroke}"/>"#, r.x, r.y, r.w, r.h);
        let _ = write!(out, r#"<text x="{}" y="{}" font-size="{TEXT}" font-weight="600" fill="{muted}">{}</text>"#, r.x + CORNER, r.y + TEXT + CORNER, shown(&group.label));
    }
    links.iter().for_each(|link| write_link(&mut out, spec, link, theme));
    for item in &spec.items {
        let r = item.rect();
        let fill = item.tint.map_or(paint(theme.bg_card), |tint| paint(tint_colors(tint, theme).background));
        let _ = write!(out, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{CORNER}" fill="{fill}" stroke="{border}"/>"#, r.x, r.y, r.w, r.h);
        let title = cards.get(&item.post).map_or(String::new(), |card| shown(&card.title));
        let _ = write!(out, r#"<text x="{}" y="{}" font-size="{TEXT}" fill="{text}">{title}</text>"#, r.x + CORNER * 2, r.y + TEXT + CORNER * 2);
    }
    out.push_str("</svg>");
    out
}

impl super::panel::CanvasPanel {
    /// The open canvas's name (fit for a file name) and its picture.
    pub fn export_svg(&self) -> Option<(String, String)> {
        let canvas = self.open()?;
        let name: String = canvas.name.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).collect();
        let name = if name.trim().is_empty() { "canvas".to_string() } else { name.trim().to_string() };
        Some((name, board_svg(&canvas.spec, &self.data.cards, &self.all_links(), &self.theme)))
    }
}
