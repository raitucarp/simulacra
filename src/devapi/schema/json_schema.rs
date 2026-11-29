//! JSON Schema (draft 2020-12, as OpenAPI 3.1 and OpenRPC use it) of the type language.

use super::{Field, Ty, TYPES};
use serde_json::{json, Map, Value};

/// Prefix of a reference to a named object type.
const REF_PREFIX: &str = "#/components/schemas/";

/// The schema of `ty`; named objects are references into `components.schemas`.
pub fn ty_schema(ty: Ty) -> Value {
    match ty {
        Ty::Str => json!({ "type": "string" }),
        Ty::Int => json!({ "type": "integer" }),
        Ty::Float => json!({ "type": "number" }),
        Ty::Bool => json!({ "type": "boolean" }),
        Ty::Json => json!({}),
        Ty::Obj(name) => json!({ "$ref": format!("{REF_PREFIX}{name}") }),
        Ty::List(item) => json!({ "type": "array", "items": ty_schema(*item) }),
    }
}

/// The schema of one field, with its description.
pub fn field_schema(field: &Field) -> Value {
    let mut schema = ty_schema(field.ty);
    if let Value::Object(map) = &mut schema {
        if !map.contains_key("$ref") {
            map.insert("description".into(), field.doc.into());
        }
    }
    schema
}

/// An object schema with `fields` as its properties.
pub fn object_schema(doc: &str, fields: &[Field]) -> Value {
    let properties: Map<String, Value> = fields.iter().map(|field| (field.name.to_string(), field_schema(field))).collect();
    let required: Vec<&str> = fields.iter().filter(|field| field.required).map(|field| field.name).collect();
    let mut schema = json!({ "type": "object", "description": doc, "properties": properties });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

/// `components.schemas`: every named object type, plus the RFC 9457 problem.
pub fn components() -> Value {
    let mut schemas: Map<String, Value> = TYPES.iter().map(|def| (def.name.to_string(), object_schema(def.doc, def.fields))).collect();
    schemas.insert("Problem".into(), problem_schema());
    Value::Object(schemas)
}

/// RFC 9457 problem details, with the JSON-RPC code of the same error.
fn problem_schema() -> Value {
    json!({
        "type": "object",
        "description": "RFC 9457 problem details (application/problem+json).",
        "properties": {
            "type": { "type": "string", "description": "Problem type URI." },
            "title": { "type": "string" },
            "status": { "type": "integer" },
            "detail": { "type": "string" },
            "code": { "type": "integer", "description": "The JSON-RPC error code of the same error." },
            "data": { "description": "Extra details (candidates of an ambiguous target…)." }
        },
        "required": ["type", "title", "status"]
    })
}
