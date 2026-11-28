//! Query strings as method parameters: each value is read as the type the catalogue gives the
//! parameter (`limit=10` is an integer, `kinds=a,b` a list).

use crate::devapi::catalogue::method;
use crate::devapi::error::DevError;
use crate::devapi::schema::Ty;
use serde_json::{Map, Value};
use std::collections::HashMap;

/// The query parameters of `method_name`, typed.
pub fn typed_query(method_name: &str, query: &HashMap<String, String>) -> Result<Value, DevError> {
    let spec = method(method_name).ok_or_else(|| DevError::internal(format!("{method_name} is not catalogued")))?;
    let mut params = Map::new();
    for (name, raw) in query {
        let field = spec.param(name).ok_or_else(|| DevError::invalid_params(format!("unknown query parameter `{name}`")))?;
        let value = typed(field.ty, raw).ok_or_else(|| DevError::invalid_params(format!("`{name}={raw}` has the wrong type")))?;
        params.insert(name.clone(), value);
    }
    Ok(Value::Object(params))
}

fn typed(ty: Ty, raw: &str) -> Option<Value> {
    match ty {
        Ty::Str => Some(Value::from(raw)),
        Ty::Int => raw.parse::<i64>().ok().map(Value::from),
        Ty::Float => raw.parse::<f64>().ok().map(Value::from),
        Ty::Bool => match raw {
            "true" | "1" | "" => Some(Value::Bool(true)),
            "false" | "0" => Some(Value::Bool(false)),
            _ => None,
        },
        Ty::List(item) => raw.split(',').filter(|part| !part.is_empty()).map(|part| typed(*item, part)).collect::<Option<Vec<_>>>().map(Value::from),
        Ty::Json | Ty::Obj(_) => serde_json::from_str(raw).ok(),
    }
}
