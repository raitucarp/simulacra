//! The OpenAPI 3.1 document of the REST façade: one operation per resource and verb, listing the
//! catalogue methods it reaches (`x-rpc-methods`).

use super::{DESCRIPTION, TITLE};
use crate::devapi::catalogue::{methods, API_VERSION};
use crate::devapi::config::DEFAULT_HTTP_PORT;
use crate::devapi::schema::{components, field_schema, object_schema, ty_schema, Field, MethodSpec, Verb};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// The document.
pub fn openapi() -> Value {
    let mut groups: BTreeMap<(&str, Verb), Vec<&MethodSpec>> = BTreeMap::new();
    for spec in methods() {
        if let Some(rest) = spec.rest {
            groups.entry((rest.path, rest.verb)).or_default().push(spec);
        }
    }
    let mut paths = Map::new();
    for ((path, verb), specs) in groups {
        let item = paths.entry(path.to_string()).or_insert_with(|| json!({}));
        item[verb.name().to_ascii_lowercase()] = operation(path, verb, &specs);
    }
    json!({
        "openapi": "3.1.0",
        "info": { "title": TITLE, "version": API_VERSION, "description": DESCRIPTION },
        "servers": [{ "url": format!("http://127.0.0.1:{DEFAULT_HTTP_PORT}/api/v1") }],
        "security": [{ "bearer": [] }],
        "paths": paths,
        "components": {
            "securitySchemes": { "bearer": { "type": "http", "scheme": "bearer" } },
            "schemas": components(),
        },
    })
}

/// The names of `{…}` segments of `path`.
pub fn path_params(path: &str) -> Vec<&str> {
    path.split('/').filter_map(|segment| segment.strip_prefix('{').and_then(|s| s.strip_suffix('}'))).collect()
}

/// The body field naming the method on a shared route (`type` of inputs, `for` of waits).
fn discriminator(path: &str) -> Option<&'static str> {
    if path.ends_with("/inputs") {
        Some("type")
    } else if path.ends_with("/waits") {
        Some("for")
    } else {
        None
    }
}

fn operation(path: &str, verb: Verb, specs: &[&MethodSpec]) -> Value {
    let in_path = path_params(path);
    let mut parameters: Vec<Value> = in_path.iter().map(|name| json!({ "name": name, "in": "path", "required": true, "schema": { "type": "string" } })).collect();
    let mut op = json!({
        "operationId": format!("{}{}", verb.name().to_ascii_lowercase(), specs[0].graphql_name()),
        "summary": specs.iter().map(|spec| spec.summary).collect::<Vec<_>>().join(" / "),
        "x-rpc-methods": specs.iter().map(|spec| spec.name).collect::<Vec<_>>(),
        "responses": responses(path, verb, specs),
    });
    let rest_of = |spec: &MethodSpec| spec.params.iter().filter(|field| !in_path.contains(&field.name)).copied().collect::<Vec<Field>>();
    if matches!(verb, Verb::Get | Verb::Delete) {
        let mut seen = Vec::new();
        for field in specs.iter().flat_map(|spec| rest_of(spec)).filter(|field| !matches!(field.ty, crate::devapi::schema::Ty::Json)) {
            if !seen.contains(&field.name) {
                seen.push(field.name);
                parameters.push(json!({ "name": field.name, "in": "query", "required": false, "description": field.doc, "schema": field_schema(&field) }));
            }
        }
    } else {
        let bodies: Vec<Value> = specs.iter().map(|spec| body_schema(spec, &rest_of(spec), discriminator(path))).collect();
        let schema = if bodies.len() == 1 { bodies[0].clone() } else { json!({ "oneOf": bodies }) };
        op["requestBody"] = json!({ "required": false, "content": { "application/json": { "schema": schema } } });
    }
    op["parameters"] = Value::from(parameters);
    op
}

/// The body schema of one method on a write route.
fn body_schema(spec: &MethodSpec, fields: &[Field], discriminator: Option<&str>) -> Value {
    let mut schema = object_schema(spec.summary, fields);
    if let (Some(key), Some((_, kind))) = (discriminator, spec.name.split_once('.')) {
        schema["properties"][key] = json!({ "const": kind });
        schema["required"] = json!([key]);
    }
    schema["title"] = Value::from(spec.name);
    schema
}

fn responses(path: &str, verb: Verb, specs: &[&MethodSpec]) -> Value {
    let results: Vec<Value> = specs.iter().map(|spec| ty_schema(spec.result)).collect();
    let schema = if results.windows(2).all(|pair| pair[0] == pair[1]) { results[0].clone() } else { json!({ "oneOf": results }) };
    let mut content = json!({ "application/json": { "schema": schema } });
    if path == "/snapshots/{id}" && verb == Verb::Get {
        content["image/png"] = json!({ "schema": { "type": "string", "contentMediaType": "image/png" } });
    }
    if path == "/events" {
        content["text/event-stream"] = json!({ "schema": { "type": "string" } });
    }
    let (status, description) = match (verb, path) {
        (Verb::Post, "/windows/{window}/snapshots") => ("201", "Created; `Location` names the snapshot."),
        (Verb::Delete, _) => ("204", "Deleted."),
        (Verb::Post, "/app/quit") => ("202", "Quitting."),
        _ => ("200", "OK."),
    };
    let problem = json!({ "application/problem+json": { "schema": { "$ref": "#/components/schemas/Problem" } } });
    let ok = if status == "204" { json!({ "description": description }) } else { json!({ "description": description, "content": content }) };
    let mut responses = Map::new();
    responses.insert(status.to_string(), ok);
    responses.insert("default".into(), json!({ "description": "An RFC 9457 problem.", "content": problem }));
    Value::Object(responses)
}
