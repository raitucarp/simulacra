//! `illustration-gemini` without the network: the request body, costs, replies, redaction,
//! the ledger and job resolution.

use super::helpers::Scratch;
use super::process::{Tree, PACK};
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::gemini::client::redact;
use crate::illustration_tools::gemini::cost::{actual, estimate, image_price, prompt_tokens};
use crate::illustration_tools::gemini::jobs::{resolve, JobSources};
use crate::illustration_tools::gemini::ledger::{append, ledger_path, record, total};
use crate::illustration_tools::gemini::request::{body, elided, endpoint, mime_of, IMAGE_ONLY};
use crate::illustration_tools::gemini::response::{ext_of, parse, Reply};
use crate::illustration_tools::sheets::{sheet_batches, write_sheet};
use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn the_body_holds_the_anchor_the_reference_and_the_prompt_in_order() {
    let request = body(("image/jpeg", b"ANCHOR"), ("image/png", b"REFERENCE"), "draw it", "16:9", "2K", &IMAGE_ONLY);
    let parts = request.pointer("/contents/0/parts").and_then(Value::as_array).expect("parts");
    let decode = |part: &Value| base64::engine::general_purpose::STANDARD.decode(part.pointer("/inline_data/data").and_then(Value::as_str).unwrap_or_default()).unwrap_or_default();
    assert_eq!((parts[0].pointer("/inline_data/mime_type"), decode(&parts[0])), (Some(&json!("image/jpeg")), b"ANCHOR".to_vec()));
    assert_eq!((parts[1].pointer("/inline_data/mime_type"), decode(&parts[1])), (Some(&json!("image/png")), b"REFERENCE".to_vec()));
    assert_eq!(parts[2], json!({"text": "draw it"}));
    assert_eq!(request["generationConfig"], json!({"responseModalities": ["IMAGE"], "imageConfig": {"aspectRatio": "16:9", "imageSize": "2K"}}));
    let shape = elided(&request);
    assert_eq!(shape.pointer("/contents/0/parts/1/inline_data/data"), Some(&json!("<12 characters of base64 elided>")));
    assert_eq!(shape["generationConfig"], request["generationConfig"]);
    assert_eq!(endpoint("gemini-nano-banana-2.1"), "https://generativelanguage.googleapis.com/v1beta/models/gemini-nano-banana-2.1:generateContent");
    assert_eq!((mime_of(Path::new("a/flat-1.JPG")), mime_of(Path::new("s.png"))), ("image/jpeg", "image/png"));
}

#[test]
fn costs_are_estimated_from_the_prices() {
    assert_eq!((image_price("1K"), image_price("2K"), image_price("4K"), image_price("8K")), (Some(0.0336), Some(0.0504), Some(0.113), None));
    assert_eq!(prompt_tokens(&"x".repeat(401)), 101);
    let expected = 0.0504 + (2 * 1120 + 100) as f64 * 1.5e-6 + 1200.0 * 7.5e-6;
    assert!((estimate(&"x".repeat(400), "2K") - expected).abs() < 1e-12);
    let usage = json!({"promptTokenCount": 3000, "candidatesTokenCount": 1680, "candidatesTokensDetails": [{"modality": "IMAGE", "tokenCount": 1680}]});
    assert!((actual(&usage, "", "2K", true) - (0.0504 + 0.0045)).abs() < 1e-12);
    assert!((actual(&usage, "", "2K", false) - 0.0045).abs() < 1e-12, "no image: only the input is billed");
}

#[test]
fn thinking_tokens_are_billed_as_text_output() {
    // The pilot's real usage: 1,161 of the 2,841 output tokens were not image.
    let usage = json!({"promptTokenCount": 4255, "candidatesTokenCount": 2841, "candidatesTokensDetails": [{"modality": "IMAGE", "tokenCount": 1680}]});
    let expected = 4255.0 * 1.5e-6 + 1161.0 * 7.5e-6 + 0.0504;
    assert!((actual(&usage, "", "2K", true) - expected).abs() < 1e-12);
}

#[test]
fn replies_give_the_first_image_or_the_reason_there_is_none() {
    let data = base64::engine::general_purpose::STANDARD.encode(b"\x89PNG fake");
    let reply = json!({"candidates": [{"content": {"parts": [{"text": "here"}, {"inlineData": {"mimeType": "image/png", "data": data}}]}, "finishReason": "STOP"}], "usageMetadata": {"promptTokenCount": 2600}});
    match parse(&reply) {
        Ok(Reply::Image { mime, bytes, usage }) => assert_eq!((mime.as_str(), bytes, usage["promptTokenCount"].as_u64()), ("image/png", b"\x89PNG fake".to_vec(), Some(2600))),
        other => panic!("expected an image: {other:?}"),
    }
    let refused = json!({"candidates": [{"content": {"parts": [{"text": "I can't draw that."}]}, "finishReason": "IMAGE_SAFETY"}]});
    match parse(&refused) {
        Ok(Reply::NoImage { reason, .. }) => assert!(reason.contains("finishReason IMAGE_SAFETY") && reason.contains("I can't draw that."), "{reason}"),
        other => panic!("expected no image: {other:?}"),
    }
    let blocked = json!({"promptFeedback": {"blockReason": "PROHIBITED_CONTENT"}});
    assert!(matches!(parse(&blocked), Ok(Reply::NoImage { reason, .. }) if reason.contains("blocked: PROHIBITED_CONTENT")));
    assert_eq!((ext_of("image/jpeg"), ext_of("image/png"), ext_of("image/webp")), ("jpg", "png", "webp"));
}

#[test]
fn the_key_is_redacted_from_errors() {
    let key = "AIzaSyTESTKEY-0123456789";
    let text = redact(&format!("HTTP 400: API key {key} not valid; see https://x/?key={key}&alt=json"), key);
    assert!(!text.contains(key), "{text}");
    assert!(text.contains("[redacted]"));
}

#[test]
fn the_ledger_records_each_request_and_the_running_total() {
    let tmp = Scratch::new("apiledger");
    let path = ledger_path(&tmp.path().join("inbox").join(PACK));
    assert!(path.ends_with("_api/ledger.jsonl") || path.ends_with("_api\\ledger.jsonl"));
    assert_eq!(total(&path), 0.0);
    let usage = json!({"promptTokenCount": 3000});
    append(&path, &record("pilot-g4-01", "gemini-nano-banana-2.1", "2K", &usage, 0.0549, false)).expect("appended");
    append(&path, &record("pilot-g4-02", "gemini-nano-banana-2.1", "2K", &usage, 0.05, true)).expect("appended");
    assert!((total(&path) - 0.1049).abs() < 1e-9);
    let first: Value = serde_json::from_str(std::fs::read_to_string(&path).expect("ledger").lines().next().unwrap_or_default()).expect("json line");
    let mut fields: Vec<&str> = first.as_object().expect("object").keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(fields, ["at", "batch", "cost_usd", "job", "model", "size", "usageMetadata"]);
}

#[test]
fn jobs_are_sheets_when_composed_else_catalog_keys() {
    let tree = Tree::new("apijobs", &[("splash/brand", Some((160, 120))), ("empty/a", Some((240, 160))), ("empty/b", Some((240, 160)))]);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    for (id, entries) in sheet_batches(&catalog, None, &[]) {
        write_sheet(PACK, &id, &entries, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), true).expect("sheet");
    }
    let sources = JobSources { catalog: &catalog, pack: PACK, sheets: &tree.dir("sheets"), refs_magenta: &tree.dir("refs-magenta") };
    let sheet = resolve(&sources, "empty-01").expect("sheet job");
    assert!(sheet.sheet && sheet.aspect == "16:9" && sheet.prompt.contains("Row 1, cell 2:") && sheet.reference.ends_with("empty-01.png"));
    let single = resolve(&sources, "splash/brand").expect("single job");
    assert!(!single.sheet && single.aspect == "4:3" && single.prompt.contains("160x120"));
    assert!(resolve(&sources, "nope/nothing").is_err());
}
