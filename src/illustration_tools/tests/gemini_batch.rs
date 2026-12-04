//! Batch mode without the network: the input lines, where a batch stands, reading result lines
//! and saving them at half price.

use super::helpers::Scratch;
use super::process::PACK;
use crate::illustration_tools::gemini::batch::{job_of, jsonl_line, phase, result_lines, submitted_path, Phase, Submitted};
use crate::illustration_tools::gemini::batch_cli::save_results;
use crate::illustration_tools::gemini::cost::actual;
use crate::illustration_tools::gemini::ledger::{ledger_path, total};
use base64::Engine;
use serde_json::{json, Value};

#[test]
fn each_input_line_is_a_key_and_a_request() {
    let request = json!({"contents": [{"parts": [{"text": "draw"}]}]});
    let line: Value = serde_json::from_str(&jsonl_line("splash/brand", &request)).expect("json");
    assert_eq!(line, json!({"key": "splash/brand", "request": request}));
    assert!(!jsonl_line("a", &request).contains('\n'), "one line");
}

#[test]
fn a_batch_is_waiting_done_or_ended() {
    let running = json!({"name": "batches/1", "metadata": {"state": "JOB_STATE_RUNNING"}});
    assert_eq!(phase(&running), Phase::Waiting("JOB_STATE_RUNNING".into()));
    assert_eq!(phase(&json!({"state": "BATCH_STATE_PENDING"})), Phase::Waiting("BATCH_STATE_PENDING".into()));
    let done = json!({"metadata": {"state": "JOB_STATE_SUCCEEDED"}, "done": true, "response": {"responsesFile": "files/out-1"}});
    assert_eq!(phase(&done), Phase::Succeeded("files/out-1".into()));
    assert_eq!(phase(&json!({"state": "JOB_STATE_SUCCEEDED", "dest": {"fileName": "files/out-2"}})), Phase::Succeeded("files/out-2".into()));
    assert!(matches!(phase(&json!({"state": "JOB_STATE_SUCCEEDED"})), Phase::Ended(why) if why.contains("without a responses file")));
    assert_eq!(phase(&json!({"metadata": {"state": "JOB_STATE_EXPIRED"}})), Phase::Ended("JOB_STATE_EXPIRED".into()));
    assert!(matches!(phase(&json!({"metadata": {"state": "JOB_STATE_FAILED"}, "error": {"code": 3}})), Phase::Ended(why) if why.contains("\"code\":3")));
    assert_eq!(phase(&json!({})), Phase::Waiting("STATE_UNKNOWN".into()));
}

#[test]
fn result_lines_carry_their_key_and_reply_or_error() {
    let text = "{\"key\":\"a\",\"response\":{\"x\":1}}\n\n{\"key\":\"b\",\"error\":{\"code\":8}}\nnot json\n{\"response\":{\"y\":2}}\n";
    let lines = result_lines(text);
    assert_eq!(lines.len(), 4, "the blank line is left out");
    assert_eq!(lines[0], (Some("a".into()), Ok(json!({"x": 1}))));
    assert!(matches!(&lines[1], (Some(k), Err(e)) if k == "b" && e.contains("\"code\":8")));
    assert!(matches!(&lines[2], (None, Err(e)) if e.contains("unreadable")));
    assert_eq!(lines[3], (None, Ok(json!({"y": 2}))));
    let jobs = vec![("a".to_string(), "pa".to_string()), ("b".to_string(), "pb".to_string())];
    assert_eq!(job_of(Some("b"), 0, &jobs), Some(("b".into(), "pb".into())));
    assert_eq!(job_of(None, 1, &jobs), Some(("b".into(), "pb".into())), "a line without a key is the job at its position");
    assert_eq!(job_of(None, 5, &jobs), None);
}

#[test]
fn collected_images_are_saved_and_cost_half() {
    let tmp = Scratch::new("batchsave");
    let inbox = tmp.path().join("inbox").join(PACK);
    let png = base64::engine::general_purpose::STANDARD.encode(b"PNGBYTES");
    let usage = json!({"promptTokenCount": 2600, "candidatesTokenCount": 1680, "candidatesTokensDetails": [{"modality": "IMAGE", "tokenCount": 1680}], "thoughtsTokenCount": 1000});
    let reply = json!({"candidates": [{"content": {"parts": [{"inlineData": {"mimeType": "image/jpeg", "data": png}}]}}], "usageMetadata": usage});
    let jobs = vec![("mbti-d5-01".to_string(), "p".to_string()), ("splash/brand".to_string(), "q".to_string())];
    let submitted = Submitted { name: "batches/9".into(), model: "m".into(), size: "2K".into(), jobs, at: String::new() };
    let text = format!("{}\n{}\n", json!({"key": "splash/brand", "response": reply}), json!({"key": "mbti-d5-01", "error": {"code": 13}}));
    save_results(&inbox, &submitted, &text);
    assert_eq!(std::fs::read(inbox.join("splash").join("brand.jpg")).expect("the single is saved under its key"), b"PNGBYTES");
    assert!(!inbox.join("mbti-d5-01.jpg").exists(), "an error saves nothing");
    let ledger = std::fs::read_to_string(ledger_path(&inbox)).expect("ledger");
    assert_eq!(ledger.lines().count(), 1, "only the reply is recorded");
    let line: Value = serde_json::from_str(ledger.lines().next().unwrap_or_default()).expect("json");
    assert_eq!((line["job"].as_str(), line["batch"].as_bool()), (Some("splash/brand"), Some(true)));
    let full = actual(&usage, "q", "2K", true);
    assert!((total(&ledger_path(&inbox)) - full / 2.0).abs() < 1e-12, "half of {full}");
    assert!(submitted_path(&inbox).ends_with("_api/batch.json") || submitted_path(&inbox).ends_with("_api\\batch.json"));
}
