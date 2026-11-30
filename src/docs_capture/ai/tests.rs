use super::answer;
use serde_json::json;

fn dot(a: &[serde_json::Value], b: &[serde_json::Value]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x.as_f64().unwrap_or_default() * y.as_f64().unwrap_or_default()).sum()
}

#[test]
fn a_chat_answer_is_prose_about_the_request_and_never_changes() {
    let request = json!({ "model": "any", "messages": [{ "role": "user", "content": "Is attention a practice of memory?" }] });
    let reply = answer("POST", "/v1/chat/completions", &request).expect("a reply");
    let text = reply["choices"][0]["message"]["content"].as_str().expect("text");
    assert!(text.contains("attention"), "{text}");
    assert_eq!(answer("POST", "/v1/chat/completions", &request), Some(reply));
}

#[test]
fn a_schema_request_gets_json_of_that_shape() {
    let schema = json!({ "type": "object", "properties": { "title": { "type": "string" }, "score": { "type": "integer", "minimum": 1, "maximum": 5 } } });
    let request = json!({ "messages": [{ "role": "user", "content": "Weigh habit and attention" }], "response_format": { "json_schema": { "schema": schema } } });
    let reply = answer("POST", "/chat/completions", &request).expect("a reply");
    let made: serde_json::Value = serde_json::from_str(reply["choices"][0]["message"]["content"].as_str().expect("text")).expect("JSON");
    assert!(made["title"].is_string() && (1..=5).contains(&made["score"].as_i64().expect("a number")), "{made}");
}

#[test]
fn an_embedding_is_stable_and_related_texts_are_closer() {
    let request = json!({ "input": ["habit forms attention", "attention and habit", "volcano eruption lava"] });
    let reply = answer("POST", "/v1/embeddings", &request).expect("a reply");
    assert_eq!(answer("POST", "/v1/embeddings", &request), Some(reply.clone()));
    let vectors: Vec<&Vec<serde_json::Value>> = reply["data"].as_array().expect("data").iter().filter_map(|item| item["embedding"].as_array()).collect();
    assert_eq!(vectors.len(), 3);
    assert!(dot(vectors[0], vectors[1]) > dot(vectors[0], vectors[2]));
    assert!((dot(vectors[0], vectors[0]) - 1.0).abs() < 1e-9, "a unit vector");
    assert!(answer("GET", "/nowhere", &json!(null)).is_none());
}
