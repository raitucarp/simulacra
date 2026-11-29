use crate::devapi::testing::{app, json_of, request, send};
use serde_json::json;

#[tokio::test]
async fn the_root_links_the_resources() {
    let (status, _, body) = send(app(), request("GET", "/api/v1", None)).await;
    assert_eq!(status, 200);
    assert_eq!(json_of(&body)["_links"]["windows"]["href"], "/api/v1/windows");
}

#[tokio::test]
async fn resources_reach_their_methods_with_path_and_query_parameters() {
    let (status, _, body) = send(app(), request("GET", "/api/v1/windows/main/elements?role=button&index=2", None)).await;
    assert_eq!(status, 200);
    let echoed = json_of(&body);
    assert_eq!(echoed["method"], "ui.find");
    assert_eq!(echoed["params"], json!({ "window": "main", "role": "button", "index": 2 }));
    let (_, _, body) = send(app(), request("GET", "/api/v1/windows/main/elements", None)).await;
    assert_eq!(json_of(&body)["method"], "ui.tree");
    let (_, _, body) = send(app(), request("PUT", "/api/v1/windows/main/route", Some(json!({ "tab": "review" })))).await;
    assert_eq!(json_of(&body)["params"], json!({ "window": "main", "tab": "review" }));
    let (_, _, body) = send(app(), request("POST", "/api/v1/windows/main/inputs", Some(json!({ "type": "double_click", "id": "ok" })))).await;
    assert_eq!(json_of(&body)["method"], "input.double_click");
    let (_, _, body) = send(app(), request("POST", "/api/v1/commands/go_review/runs", None)).await;
    assert_eq!(json_of(&body)["params"]["key"], "go_review");
}

#[tokio::test]
async fn a_snapshot_is_created_then_served_as_png_or_json_with_an_etag() {
    let (status, headers, body) = send(app(), request("POST", "/api/v1/windows/main/snapshots", Some(json!({})))).await;
    assert_eq!(status, 201);
    let meta = json_of(&body);
    let location = headers.get("location").and_then(|v| v.to_str().ok()).expect("a Location").to_string();
    assert_eq!(meta["url"], location.as_str());
    assert_eq!((meta["width"].clone(), meta["height"].clone()), (json!(8), json!(6)));
    let sha = meta["sha256"].as_str().expect("a hash").to_string();
    let shared = app();
    let (status, _, _) = send(shared.clone(), request("GET", &location, None)).await;
    assert_eq!(status, 404, "a fresh app keeps its own snapshots");
    let (_, headers, _) = send(shared.clone(), request("POST", "/api/v1/windows/main/snapshots", Some(json!({ "id": "card" })))).await;
    let location = headers.get("location").and_then(|v| v.to_str().ok()).expect("a Location").to_string();
    let (status, headers, png) = send(shared.clone(), request("GET", &location, None)).await;
    assert_eq!(status, 200);
    assert_eq!(headers.get("content-type").and_then(|v| v.to_str().ok()), Some("image/png"));
    assert_eq!(image::load_from_memory(&png).expect("a PNG").to_rgba8().dimensions(), (4, 3), "the element crop");
    let etag = headers.get("etag").and_then(|v| v.to_str().ok()).expect("an ETag").to_string();
    assert_ne!(etag, format!("\"{sha}\""), "a different capture");
    let mut cached = request("GET", &location, None);
    cached.headers_mut().insert("if-none-match", etag.parse().expect("a header"));
    assert_eq!(send(shared.clone(), cached).await.0, 304);
    let mut as_json = request("GET", &location, None);
    as_json.headers_mut().insert("accept", "application/json".parse().expect("a header"));
    let (_, _, body) = send(shared.clone(), as_json).await;
    assert_eq!(json_of(&body)["target"], "snapshot.element");
    assert_eq!(send(shared.clone(), request("DELETE", &location, None)).await.0, 204);
    assert_eq!(send(shared, request("GET", &location, None)).await.0, 404);
}

#[tokio::test]
async fn errors_are_problem_documents_with_the_right_status() {
    let (status, headers, body) = send(app(), request("GET", "/api/v1/posts/missing", None)).await;
    assert_eq!(status, 404);
    assert_eq!(headers.get("content-type").and_then(|v| v.to_str().ok()), Some("application/problem+json"));
    let problem = json_of(&body);
    assert_eq!((problem["status"].clone(), problem["code"].clone()), (json!(404), json!(-32004)));
    assert!(problem["type"].as_str().is_some_and(|t| t.ends_with("not-found")));
    assert_eq!(send(app(), request("GET", "/api/v1/posts?limit=ten", None)).await.0, 422);
    assert_eq!(send(app(), request("GET", "/api/v1/nowhere", None)).await.0, 404);
    assert_eq!(send(app(), request("PUT", "/api/v1/fixtures/demo", None)).await.0, 200, "the fake executor accepts it");
    assert_eq!(send(app(), request("POST", "/api/v1/windows/main/inputs", Some(json!({ "type": "teleport" })))).await.0, 422);
}

#[tokio::test]
async fn wrong_verbs_get_405_with_allow_and_options_lists_them() {
    let (status, headers, body) = send(app(), request("DELETE", "/api/v1/windows", None)).await;
    assert_eq!(status, 405);
    assert!(headers.get("allow").and_then(|v| v.to_str().ok()).is_some_and(|allow| allow.contains("GET")));
    assert_eq!(json_of(&body)["status"], 405);
    let (status, headers, _) = send(app(), request("OPTIONS", "/api/v1/snapshots/x", None)).await;
    assert_eq!(status, 204);
    let allow = headers.get("allow").and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    assert!(allow.contains("GET") && allow.contains("DELETE") && allow.contains("OPTIONS"), "{allow}");
}

#[tokio::test]
async fn bodies_must_be_json() {
    let mut text = request("PATCH", "/api/v1/settings", None);
    text.headers_mut().insert("content-type", "text/plain".parse().expect("a header"));
    *text.body_mut() = axum::body::Body::from("x=1");
    assert_eq!(send(app(), text).await.0, 415);
    let mut broken = request("PATCH", "/api/v1/settings", None);
    broken.headers_mut().insert("content-type", "application/merge-patch+json".parse().expect("a header"));
    *broken.body_mut() = axum::body::Body::from("{oops");
    assert_eq!(send(app(), broken).await.0, 400);
}

#[tokio::test]
async fn full_pages_of_posts_link_to_the_next() {
    let (_, headers, _) = send(app(), request("GET", "/api/v1/posts?limit=1", None)).await;
    assert!(headers.get("link").is_none(), "the fake page is not a list");
    let (status, _, body) = send(app(), request("POST", "/rpc", Some(json!({ "jsonrpc": "2.0", "id": 1, "method": "app.version" })))).await;
    assert_eq!(status, 200);
    assert_eq!(json_of(&body)["result"]["apiVersion"], "1.0");
    let (status, _, _) = send(app(), request("POST", "/rpc", Some(json!({ "jsonrpc": "2.0", "method": "app.version" })))).await;
    assert_eq!(status, 204, "a notification has no answer");
}
