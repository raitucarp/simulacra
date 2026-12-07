//! The views-and-tables tools: six hats' lanes, the decision matrix's scoring and the Zwicky
//! box's combinations, their prompts and outputs.

use super::matrix::parse_key;
use super::table::cell_key;
use super::*;
use crate::domain::PostId;

fn cell(row: u8, col: u8) -> Place {
    Place::Cell { row, col }
}

#[test]
fn six_hats_has_a_lane_per_hat_and_the_blue_hat_steers_to_a_to_do() {
    let keys: Vec<&str> = regions(ToolKey::SixHats).iter().map(|region| region.key).collect();
    assert_eq!(keys, ["white", "red", "black", "yellow", "green", "blue"]);
    assert_eq!(region_at(ToolKey::SixHats, &Place::Lane(2)).map(|r| r.key), Some("black"));
    assert!(region_at(ToolKey::SixHats, &Place::Lane(6)).is_none());
    assert_eq!(output_of(ToolKey::SixHats, &Place::Lane(5)), Some(PieceOutput::Todo { due: None }));
    assert_eq!(output_of(ToolKey::SixHats, &Place::Lane(1)), None);
    assert_eq!(move_targets(ToolKey::SixHats).count(), 6);
}

#[test]
fn every_hat_is_told_its_own_role() {
    let line = |lane| fill_in_line(ToolKey::SixHats, "Move to Lisbon?", &Place::Lane(lane)).unwrap();
    assert!(line(0).contains("white hat") && line(0).contains("no opinion"));
    assert!(line(1).contains("red hat") && line(1).contains("feeling"));
    assert!(line(2).contains("black hat") && line(2).contains("risk"));
    assert!(line(3).contains("yellow hat") && line(3).contains("benefit"));
    assert!(line(4).contains("green hat") && line(4).contains("new idea"));
    assert!(line(5).contains("blue hat") && line(5).contains("next step"));
}

#[test]
fn a_table_reads_any_cell_as_its_kind_and_moves_nowhere() {
    let key = |tool, row, col| region_at(tool, &cell(row, col)).map(|r| r.key);
    assert_eq!(key(ToolKey::DecisionMatrix, 7, 0), Some("option"));
    assert_eq!(key(ToolKey::DecisionMatrix, 0, 4), Some("criterion"));
    assert_eq!(key(ToolKey::DecisionMatrix, 3, 2), Some("score"));
    assert_eq!(key(ToolKey::DecisionMatrix, 0, 0), None);
    assert_eq!(key(ToolKey::ZwickyBox, 0, 3), Some("parameter"));
    assert_eq!(key(ToolKey::ZwickyBox, 5, 3), Some("value"));
    assert_eq!(key(ToolKey::ZwickyBox, 2, 0), None);
    assert_eq!(move_targets(ToolKey::DecisionMatrix).count(), 0);
    assert_eq!(output_of(ToolKey::DecisionMatrix, &cell(2, 0)), Some(PieceOutput::Todo { due: None }));
    assert_eq!(output_of(ToolKey::DecisionMatrix, &cell(2, 1)), None);
}

#[test]
fn scores_come_from_the_cell_or_its_first_piece_and_weights_make_the_total() {
    assert_eq!((leading_score("4 — fits the budget"), leading_score(" 5/5"), leading_score("9 ways"), leading_score("Cheap")), (Some(4), Some(5), None, None));
    let pieces = [(cell(1, 0), "Rent"), (cell(2, 0), "Buy"), (cell(0, 1), "Cost"), (cell(0, 2), "Freedom"), (cell(1, 1), "4 — cheaper"), (cell(1, 1), "2 — later"), (cell(2, 1), "2 — a loan"), (cell(1, 2), "2 — a landlord"), (cell(2, 2), "5 — mine")];
    let read = |spec: &FrameSpec| Matrix::read(spec, pieces.iter().map(|(place, text)| (place, *text)));
    let mut spec = FrameSpec::new(ToolKey::DecisionMatrix, None);
    let matrix = read(&spec);
    assert_eq!((matrix.size, matrix.score(1, 1), matrix.weight(1)), (TableSize { rows: 2, cols: 2 }, Some(4), 1));
    assert_eq!((matrix.total(1), matrix.total(2)), (6, 7));
    assert!(matrix.wins(2) && !matrix.wins(1));
    TableEdit::Weight { col: 1, weight: 3 }.apply(&mut spec);
    TableEdit::Score { row: 2, col: 2, score: Some(9) }.apply(&mut spec);
    let matrix = read(&spec);
    assert_eq!((matrix.weight(1), matrix.score(2, 2), matrix.is_set(2, 2), matrix.is_set(1, 1)), (3, Some(5), true, false));
    assert_eq!((matrix.total(1), matrix.total(2)), (14, 11));
    assert!(matrix.wins(1) && !matrix.wins(2));
    TableEdit::Score { row: 2, col: 1, score: Some(3) }.apply(&mut spec);
    let matrix = read(&spec);
    assert!(matrix.wins(1) && matrix.wins(2), "ties all win");
    TableEdit::Score { row: 2, col: 1, score: None }.apply(&mut spec);
    assert_eq!(read(&spec).score(2, 1), Some(2), "back to what its piece says");
}

#[test]
fn an_empty_matrix_has_no_winner_and_score_keys_read_back() {
    let matrix = Matrix::read(&FrameSpec::new(ToolKey::DecisionMatrix, None), [(&cell(1, 0), "Rent")]);
    assert!(matrix.best().is_none() && !matrix.wins(1));
    assert_eq!(parse_key(&cell_key(3, 2)), Some((3, 2)));
    assert_eq!(parse_key("x,2"), None);
}

#[test]
fn agents_fill_empty_scores_then_a_new_row_and_column() {
    let filled = [cell(1, 0), cell(2, 0), cell(0, 1), cell(1, 1)];
    assert_eq!(places_to_fill(ToolKey::DecisionMatrix, &filled), vec![cell(2, 1), cell(3, 0), cell(0, 2)]);
    assert_eq!(places_to_fill(ToolKey::DecisionMatrix, &[]), vec![cell(1, 0), cell(0, 1)]);
    let zwicky = [cell(0, 1), cell(1, 1), cell(2, 1), cell(0, 2)];
    assert_eq!(places_to_fill(ToolKey::ZwickyBox, &zwicky), vec![cell(3, 1), cell(1, 2), cell(0, 3)]);
    assert_eq!(places_to_fill(ToolKey::SixHats, &[]).len(), 6);
}

#[test]
fn a_score_ask_names_its_option_and_criterion_and_wants_a_reason() {
    let (o, c, s) = (cell(1, 0), cell(0, 1), cell(1, 1));
    let pieces = [(&o, "Rent a flat"), (&c, "Monthly cost")];
    let context = context_line(ToolKey::DecisionMatrix, &s, &pieces);
    assert_eq!(context, "The option is \"Rent a flat\". The criterion is \"Monthly cost\".");
    let line = fill_in_with(ToolKey::DecisionMatrix, "Where to live?", &s, &context).unwrap();
    assert!(line.contains(&context) && line.contains("from 1 (poor) to 5") && line.contains("one-line reason"), "{line}");
    assert_eq!(context_line(ToolKey::DecisionMatrix, &cell(2, 0), &pieces), "Options already listed: \"Rent a flat\".");
    assert_eq!(context_line(ToolKey::ZwickyBox, &cell(0, 2), &pieces), "Parts already listed: \"Monthly cost\".");
    assert_eq!(context_line(ToolKey::ZwickyBox, &cell(1, 1), &pieces), "The part is \"Monthly cost\".");
    assert_eq!(context_line(ToolKey::SixHats, &Place::Lane(0), &pieces), "");
    assert!(!fill_in_line(ToolKey::ZwickyBox, "Q", &cell(1, 1)).unwrap().contains("  "));
}

#[test]
fn a_zwicky_combination_takes_one_picked_value_per_part() {
    let ids: Vec<PostId> = (0..5).map(|n| PostId::new(format!("p{n}"))).collect();
    let places = [cell(0, 1), cell(1, 1), cell(2, 1), cell(0, 2), cell(1, 2)];
    let texts = ["Power", "Solar", "Wind", "Size", "Pocket"];
    let pieces: Vec<(&PostId, &Place, &str)> = (0..5).map(|n| (&ids[n], &places[n], texts[n])).collect();
    let mut spec = FrameSpec::new(ToolKey::ZwickyBox, None);
    assert!(combination_text(&combination(&spec, &pieces)).is_none());
    TableEdit::Pick { col: 1, piece: Some(ids[2].clone()) }.apply(&mut spec);
    TableEdit::Pick { col: 2, piece: Some(ids[4].clone()) }.apply(&mut spec);
    TableEdit::Pick { col: 3, piece: Some(ids[1].clone()) }.apply(&mut spec);
    assert_eq!(combination_text(&combination(&spec, &pieces)).unwrap(), "Wind + Pocket\n\n- Power: Wind\n- Size: Pocket");
    TableEdit::Pick { col: 1, piece: None }.apply(&mut spec);
    assert_eq!(combination(&spec, &pieces).len(), 1);
    assert_eq!(spec_from_json(&serde_json::to_string(&spec).unwrap()), spec);
}
