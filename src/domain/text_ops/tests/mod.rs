mod chance;
mod golden;
mod lenses;
mod registry;
mod stack;
mod world;

use super::{get, OpError, ParamValue, Params, Text};

/// Runs operator `key` on `text` with its defaults overridden by `overrides`.
pub(super) fn run(key: &str, text: &str, overrides: &[(&str, ParamValue)]) -> Result<String, OpError> {
    let op = get(key).unwrap_or_else(|| panic!("no operator {key}"));
    let params = overrides.iter().fold(op.defaults(), |params, (name, value)| params.with(name, value.clone()));
    op.apply(&Text::new(text), &params).map(Text::into_string)
}

pub(super) fn int(value: i64) -> ParamValue {
    ParamValue::Int(value)
}

pub(super) fn choice(value: &str) -> ParamValue {
    ParamValue::Text(value.to_string())
}

/// `run` that must succeed.
pub(super) fn ok(key: &str, text: &str, overrides: &[(&str, ParamValue)]) -> String {
    run(key, text, overrides).unwrap_or_else(|err| panic!("{key} failed on {text:?}: {err}"))
}

pub(super) fn empty_params() -> Params {
    Params::default()
}
