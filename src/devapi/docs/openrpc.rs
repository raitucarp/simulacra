//! The OpenRPC 1.3 document of the JSON-RPC façade.

use super::{DESCRIPTION, TITLE};
use crate::devapi::catalogue::{methods, API_VERSION};
use crate::devapi::config::{DEFAULT_HTTP_PORT, DEFAULT_TCP_PORT};
use crate::devapi::schema::{components, field_schema, ty_schema, Kind, MethodSpec, Side};
use serde_json::{json, Value};

/// The document (`rpc.discover`).
pub fn openrpc() -> Value {
    let mut all: Vec<Value> = methods().iter().map(method).collect();
    all.push(auth_method());
    json!({
        "openrpc": "1.3.2",
        "info": { "title": TITLE, "version": API_VERSION, "description": DESCRIPTION },
        "servers": [
            { "name": "http", "url": format!("http://127.0.0.1:{DEFAULT_HTTP_PORT}/rpc") },
            { "name": "websocket", "url": format!("ws://127.0.0.1:{DEFAULT_HTTP_PORT}/ws") },
            { "name": "tcp", "url": format!("tcp://127.0.0.1:{DEFAULT_TCP_PORT}"), "description": "NDJSON or Content-Length framing; `auth` first." },
        ],
        "methods": all,
        "components": { "schemas": components() },
    })
}

fn method(spec: &MethodSpec) -> Value {
    let params: Vec<Value> = spec
        .params
        .iter()
        .map(|field| json!({ "name": field.name, "required": field.required, "description": field.doc, "schema": field_schema(field) }))
        .collect();
    let kind = match spec.kind {
        Kind::Query => "query",
        Kind::Mutation => "mutation",
        Kind::Subscription => "subscription",
    };
    let rest = spec.rest.map(|rest| format!("{} /api/v1{}", rest.verb.name(), rest.path));
    json!({
        "name": spec.name,
        "summary": spec.summary,
        "paramStructure": "either",
        "params": params,
        "result": { "name": "result", "schema": ty_schema(spec.result) },
        "x-kind": kind,
        "x-runs-on": if spec.side == Side::Main { "ui-thread" } else { "server" },
        "x-graphql": spec.graphql_name(),
        "x-rest": rest,
    })
}

/// `auth`: the first call of a TCP or WebSocket session without an `Authorization` header.
fn auth_method() -> Value {
    json!({
        "name": "auth",
        "summary": "Authenticates a TCP or WebSocket session with the bearer token (its first call).",
        "paramStructure": "either",
        "params": [{ "name": "token", "required": true, "description": "The bearer token.", "schema": { "type": "string" } }],
        "result": { "name": "result", "schema": { "$ref": "#/components/schemas/Ack" } },
        "x-kind": "session",
    })
}
