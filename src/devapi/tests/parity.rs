//! Every catalogue method is reachable through every façade: its REST route answers (and is in
//! the OpenAPI document), its GraphQL field is in the SDL, JSON-RPC knows it and OpenRPC lists it.

use crate::devapi::catalogue::methods;
use crate::devapi::docs::{openapi, openrpc};
use crate::devapi::error::ErrorKind;
use crate::devapi::graphql::{schema, sdl_of};
use crate::devapi::schema::Verb;
use crate::devapi::testing::{app, dispatcher, json_of, request, send};
use serde_json::{json, Value};

/// A sample value for each path parameter.
fn sample(name: &str) -> &'static str {
    match name {
        "window" => "main",
        "key" => "go_review",
        "path" => "a/b",
        _ => "x",
    }
}

fn concrete(path: &str) -> String {
    path.split('/')
        .map(|segment| segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')).map_or(segment, |name| sample(name)))
        .collect::<Vec<_>>()
        .join("/")
}

#[tokio::test]
async fn every_rest_route_reaches_the_router() {
    for spec in methods() {
        let Some(rest) = spec.rest else { continue };
        let uri = format!("/api/v1{}", concrete(rest.path));
        let body = (rest.verb != Verb::Get && rest.verb != Verb::Delete).then(|| json!({}));
        let (status, _, reply) = send(app(), request(rest.verb.name(), &uri, body)).await;
        let unrouted = status == 405 || (status == 404 && json_of(&reply)["detail"].as_str().is_some_and(|d| d.starts_with("no such resource")));
        assert!(!unrouted, "{} {uri} ({}) is not routed: {status}", rest.verb.name(), spec.name);
    }
}

#[test]
fn every_rest_route_is_in_the_openapi_document() {
    let doc = openapi();
    for spec in methods() {
        let Some(rest) = spec.rest else { continue };
        let operation = &doc["paths"][rest.path][rest.verb.name().to_ascii_lowercase()];
        let listed = operation["x-rpc-methods"].as_array().is_some_and(|names| names.contains(&Value::from(spec.name)));
        assert!(listed, "OpenAPI {} {} lacks {}", rest.verb.name(), rest.path, spec.name);
    }
    assert_eq!(doc["openapi"], "3.1.0");
}

#[test]
fn every_routed_method_is_a_graphql_field() {
    let sdl = sdl_of(&schema(dispatcher()));
    for spec in methods().iter().filter(|spec| spec.rest.is_some()) {
        let field = format!("{}(", spec.graphql_name());
        let bare = format!("{}:", spec.graphql_name());
        assert!(sdl.contains(&field) || sdl.contains(&bare), "the SDL lacks {} ({})", spec.graphql_name(), spec.name);
    }
}

#[tokio::test]
async fn every_method_is_known_to_json_rpc_and_openrpc() {
    let doc = openrpc();
    let listed: Vec<&str> = doc["methods"].as_array().expect("methods").iter().filter_map(|m| m["name"].as_str()).collect();
    let d = dispatcher();
    for spec in methods() {
        assert!(listed.contains(&spec.name), "OpenRPC lacks {}", spec.name);
        if let Err(err) = d.call(spec.name, Value::Null).await {
            assert_ne!(err.kind, ErrorKind::MethodNotFound, "{}", spec.name);
        }
    }
    assert!(listed.contains(&"auth"));
}
