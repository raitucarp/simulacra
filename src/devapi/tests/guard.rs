use crate::devapi::testing::{app, json_of, request, send, PORT};

fn without(header: &str, uri: &str) -> axum::http::Request<axum::body::Body> {
    let mut req = request("GET", uri, None);
    req.headers_mut().remove(header);
    req
}

fn with(header: &'static str, value: &str, uri: &str) -> axum::http::Request<axum::body::Body> {
    let mut req = request("GET", uri, None);
    req.headers_mut().insert(header, value.parse().expect("a header value"));
    req
}

#[tokio::test]
async fn a_missing_or_wrong_token_is_refused() {
    let (status, headers, body) = send(app(), without("authorization", "/api/v1/app/version")).await;
    assert_eq!(status, 401);
    assert!(headers.get("www-authenticate").is_some());
    assert_eq!(json_of(&body)["code"], -32001);
    assert_eq!(send(app(), with("authorization", "Bearer wrong", "/api/v1/app/version")).await.0, 401);
    assert_eq!(send(app(), with("authorization", "Basic abc", "/rpc")).await.0, 401);
    assert_eq!(send(app(), request("GET", "/api/v1/app/version", None)).await.0, 200);
}

#[tokio::test]
async fn a_foreign_host_is_refused() {
    assert_eq!(send(app(), with("host", "evil.example:47613", "/api/v1/app/version")).await.0, 403);
    assert_eq!(send(app(), with("host", "127.0.0.1:1", "/api/v1/app/version")).await.0, 403);
    assert_eq!(send(app(), without("host", "/api/v1/app/version")).await.0, 403);
    assert_eq!(send(app(), with("host", &format!("localhost:{PORT}"), "/api/v1/app/version")).await.0, 200);
}

#[tokio::test]
async fn browser_origins_are_refused_except_the_explorers_own() {
    assert_eq!(send(app(), with("origin", "https://example.com", "/api/v1/app/version")).await.0, 403);
    assert_eq!(send(app(), with("origin", "null", "/api/v1/app/version")).await.0, 403);
    assert_eq!(send(app(), with("origin", &format!("http://127.0.0.1:{PORT}"), "/api/v1/app/version")).await.0, 200);
}

#[tokio::test]
async fn the_explorer_page_needs_no_token_but_still_a_local_host() {
    let (status, headers, body) = send(app(), without("authorization", "/explorer")).await;
    assert_eq!(status, 200);
    assert!(headers.get("content-security-policy").is_some());
    assert!(String::from_utf8_lossy(&body).contains("Simulacra API explorer"));
    let mut browser = without("authorization", "/graphql");
    browser.headers_mut().insert("accept", "text/html".parse().expect("a header"));
    assert_eq!(send(app(), browser).await.0, 200);
    let mut foreign = without("authorization", "/explorer");
    foreign.headers_mut().insert("host", "evil.example".parse().expect("a header"));
    assert_eq!(send(app(), foreign).await.0, 403);
}

#[tokio::test]
async fn an_upgrade_header_does_not_skip_the_token_elsewhere() {
    let mut sneaky = without("authorization", "/api/v1/posts");
    sneaky.headers_mut().insert("upgrade", "websocket".parse().expect("a header"));
    assert_eq!(send(app(), sneaky).await.0, 401);
}

#[tokio::test]
async fn responses_are_not_cached() {
    let (_, headers, _) = send(app(), request("GET", "/api/v1/app/version", None)).await;
    assert_eq!(headers.get("cache-control").and_then(|v| v.to_str().ok()), Some("no-store"));
}
