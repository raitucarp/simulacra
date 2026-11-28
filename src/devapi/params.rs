//! Method parameters: by name or by position, checked against the catalogue before a method runs,
//! then read through typed getters.

use super::error::{DevError, DevResult};
use super::schema::{MethodSpec, Ty};
use serde_json::{Map, Value};

/// Checked parameters of one call (absent and `null` values are left out).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Params(pub Map<String, Value>);

impl Params {
    /// Reads `value` (an object, a positional array, or nothing) as `spec`'s parameters.
    pub fn parse(spec: &MethodSpec, value: Value) -> DevResult<Self> {
        let map = match value {
            Value::Null => Map::new(),
            Value::Object(map) => map,
            Value::Array(items) if items.len() <= spec.params.len() => spec.params.iter().map(|field| field.name.to_string()).zip(items).collect(),
            Value::Array(_) => return Err(DevError::invalid_params(format!("{} takes at most {} parameters", spec.name, spec.params.len()))),
            _ => return Err(DevError::invalid_params("params must be an object or an array")),
        };
        let map: Map<String, Value> = map.into_iter().filter(|(_, value)| !value.is_null()).collect();
        for (name, value) in &map {
            let field = spec.param(name).ok_or_else(|| DevError::invalid_params(format!("{} has no parameter `{name}`", spec.name)))?;
            if !matches_ty(field.ty, value) {
                return Err(DevError::invalid_params(format!("`{name}` must be {}", ty_name(field.ty))));
            }
        }
        if let Some(missing) = spec.params.iter().find(|field| field.required && !map.contains_key(field.name)) {
            return Err(DevError::invalid_params(format!("{} needs `{}`", spec.name, missing.name)));
        }
        Ok(Self(map))
    }

    pub fn value(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    pub fn str(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(Value::as_str)
    }

    pub fn f64(&self, name: &str) -> Option<f64> {
        self.0.get(name).and_then(Value::as_f64)
    }

    pub fn i64(&self, name: &str) -> Option<i64> {
        self.0.get(name).and_then(|value| value.as_i64().or_else(|| value.as_f64().map(|f| f as i64)))
    }

    pub fn bool(&self, name: &str) -> Option<bool> {
        self.0.get(name).and_then(Value::as_bool)
    }

    /// A list of strings (empty when absent).
    pub fn strs(&self, name: &str) -> Vec<String> {
        let items = self.0.get(name).and_then(Value::as_array);
        items.map(|items| items.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
    }

    /// A required string (the catalogue already checked it is there).
    pub fn req_str(&self, name: &str) -> DevResult<&str> {
        self.str(name).ok_or_else(|| DevError::invalid_params(format!("`{name}` is required")))
    }

    /// A required number.
    pub fn req_f64(&self, name: &str) -> DevResult<f64> {
        self.f64(name).ok_or_else(|| DevError::invalid_params(format!("`{name}` is required")))
    }

    /// The window parameter (`main` by default).
    pub fn window(&self) -> &str {
        self.str("window").unwrap_or("main")
    }
}

/// Whether `value` has the type `ty`.
pub fn matches_ty(ty: Ty, value: &Value) -> bool {
    match ty {
        Ty::Str => value.is_string(),
        Ty::Int => value.is_i64() || value.is_u64() || value.as_f64().is_some_and(|f| f.fract() == 0.0),
        Ty::Float => value.is_number(),
        Ty::Bool => value.is_boolean(),
        Ty::Json => true,
        Ty::Obj(_) => value.is_object(),
        Ty::List(item) => value.as_array().is_some_and(|items| items.iter().all(|value| matches_ty(*item, value))),
    }
}

fn ty_name(ty: Ty) -> String {
    match ty {
        Ty::Str => "a string".into(),
        Ty::Int => "an integer".into(),
        Ty::Float => "a number".into(),
        Ty::Bool => "a boolean".into(),
        Ty::Json => "any JSON value".into(),
        Ty::Obj(name) => format!("a {name} object"),
        Ty::List(item) => format!("a list of {}", ty_name(*item)),
    }
}
