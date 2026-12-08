use super::board::{board_point, fitted, screen_rect, to_board, to_screen, visible};
use super::events::CardInfo;
use super::export::{board_svg, escape};
use super::link_geometry::{anchor, arrow_head, dashes, distance, midpoint, resolve, route};
use crate::domain::canvas::{BoardRect, CanvasItem, CanvasSpec, Connection, Direction, LinkKind, Routing, Side};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use std::collections::HashMap;

const FRAME: Frame = Frame { x: 100.0, y: 50.0, width: 800.0, height: 600.0 };

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

#[test]
fn the_board_origin_sits_mid_frame_and_maps_back() {
    let view = Viewport::default();
    assert!(near(to_screen(view, &FRAME, (0.0, 0.0)), (500.0, 350.0)));
    let zoomed = Viewport { pan: (30.0, -20.0), zoom: 2.0 };
    for point in [(0.0, 0.0), (120.0, -45.0), (-300.0, 260.0)] {
        assert!(near(to_board(zoomed, &FRAME, to_screen(zoomed, &FRAME, point)), point));
    }
    assert_eq!(board_point(view, &FRAME, (510.4, 339.6)), (10, -10));
    let rect = screen_rect(zoomed, &FRAME, &BoardRect::new(0, 0, 100, 40));
    assert!((rect.2 - 200.0).abs() < 0.01 && (rect.3 - 80.0).abs() < 0.01);
}

#[test]
fn a_fitted_view_shows_the_whole_board() {
    let bounds = BoardRect::new(-1000, 200, 2400, 900);
    let view = fitted(&FRAME, &bounds, 40.0);
    let shown = visible(view, &FRAME);
    assert!(shown.encloses(&bounds), "{shown:?} should hold {bounds:?}");
    let small = fitted(&FRAME, &BoardRect::new(0, 0, 50, 50), 40.0);
    assert!(small.zoom <= 1.25, "one card never fills the screen");
}

#[test]
fn connections_leave_through_the_facing_sides() {
    let (left, right) = (BoardRect::new(0, 0, 100, 50), BoardRect::new(400, 0, 100, 50));
    assert_eq!(resolve(Side::Auto, &left, &right), Side::Right);
    assert_eq!(resolve(Side::Auto, &right, &left), Side::Left);
    assert_eq!(resolve(Side::Top, &left, &right), Side::Top);
    assert!(near(anchor((0.0, 0.0, 100.0, 50.0), Side::Right), (100.0, 25.0)));
    assert!(near(anchor((0.0, 0.0, 100.0, 50.0), Side::Top), (50.0, 0.0)));
}

#[test]
fn every_routing_runs_from_end_to_end() {
    let (a, b) = ((100.0, 25.0), (400.0, 225.0));
    for routing in Routing::ALL {
        let points = route(a, Side::Right, b, Side::Left, *routing);
        assert!(near(points[0], a) && near(*points.last().unwrap(), b), "{routing:?}");
    }
    assert_eq!(route(a, Side::Right, b, Side::Left, Routing::Straight).len(), 2);
    let elbow = route(a, Side::Right, b, Side::Left, Routing::Elbow);
    assert!(elbow.windows(2).all(|p| p[0].0 == p[1].0 || p[0].1 == p[1].1), "elbows only turn at right angles");
    assert!(route(a, Side::Right, b, Side::Left, Routing::Curved).len() > 10);
}

#[test]
fn dashes_arrows_labels_and_hits() {
    let line = [(0.0, 0.0), (100.0, 0.0)];
    assert_eq!(dashes(&line, 0.0, 0.0).len(), 1);
    let pieces = dashes(&line, 10.0, 10.0);
    assert_eq!(pieces.len(), 5);
    assert!(pieces.iter().all(|(a, b)| (b.0 - a.0 - 10.0).abs() < 0.01));
    let head = arrow_head(&line, 10.0).unwrap();
    assert!(near(head[0], (100.0, 0.0)) && near(head[1], (90.0, 5.0)) && near(head[2], (90.0, -5.0)));
    assert!(arrow_head(&[(1.0, 1.0)], 10.0).is_none());
    assert!(near(midpoint(&[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0)]), (100.0, 0.0)));
    assert!((distance((50.0, 8.0), &line) - 8.0).abs() < 0.01);
    assert!((distance((130.0, 0.0), &line) - 30.0).abs() < 0.01);
}

fn card(title: &str) -> CardInfo {
    CardInfo { title: title.to_string().into(), body: "".into(), author: None, author_name: "".into(), badge: None, frame: None }
}

#[test]
fn the_board_exports_as_a_vector_image() {
    let (a, b) = (PostId::new("a"), PostId::new("b"));
    let mut spec = CanvasSpec::default();
    spec.place(CanvasItem::at(&a, 0, 0));
    spec.place(CanvasItem::at(&b, 400, 200));
    let mut link = Connection::new(1, &a, &b, LinkKind::Supports);
    link.direction = Direction::Both;
    let cards = HashMap::from([(a.clone(), card("Tea & <rain>")), (b.clone(), card(&"long ".repeat(30)))]);
    let svg = board_svg(&spec, &cards, &[link], &ThemeTokens::blank());
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    assert!(svg.contains("Tea &amp; &lt;rain&gt;"));
    assert!(svg.contains('…'), "long titles are cut");
    assert_eq!(svg.matches("<polygon").count(), 2, "both ends get arrowheads");
    assert_eq!(svg.matches("<polyline").count(), 1);
    assert!(!svg.contains('#'), "colours are written as rgb()");
    assert_eq!(escape("\"q\""), "&quot;q&quot;");
}
