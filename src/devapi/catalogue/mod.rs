//! The method catalogue: every capability of the developer API, once. JSON-RPC calls a method by
//! its name, REST reaches it through its resource, GraphQL through the field named after it, and
//! the OpenAPI, OpenRPC and SDL documents are generated from these same rows.

mod app;
mod data;
mod fields;
mod input;
mod nav;
mod snapshot;
mod ui;

use super::schema::{Field, Kind, MethodSpec, Rest, Side, Ty, Verb};
use std::sync::OnceLock;

pub use fields::{ELEMENT_QUERY, WINDOW};

/// API version (major.minor): the major changes when a method or field is removed or renamed.
pub const API_VERSION: &str = "1.0";

/// Every method, grouped as the catalogue files list them.
pub fn methods() -> &'static [MethodSpec] {
    static ALL: OnceLock<Vec<MethodSpec>> = OnceLock::new();
    ALL.get_or_init(|| {
        [app::METHODS, snapshot::METHODS, ui::METHODS, input::METHODS, nav::METHODS, data::METHODS].concat()
    })
}

/// The method called `name`.
pub fn method(name: &str) -> Option<&'static MethodSpec> {
    methods().iter().find(|spec| spec.name == name)
}

/// A query (reads only).
pub(super) const fn query(name: &'static str, summary: &'static str, side: Side, params: &'static [Field], result: Ty, rest: Option<Rest>) -> MethodSpec {
    MethodSpec { name, summary, kind: Kind::Query, side, params, result, rest }
}

/// A mutation (changes the app or the server's state).
pub(super) const fn mutation(name: &'static str, summary: &'static str, side: Side, params: &'static [Field], result: Ty, rest: Option<Rest>) -> MethodSpec {
    MethodSpec { name, summary, kind: Kind::Mutation, side, params, result, rest }
}

/// A subscription (a stream of results).
pub(super) const fn subscription(name: &'static str, summary: &'static str, params: &'static [Field], result: Ty, rest: Option<Rest>) -> MethodSpec {
    MethodSpec { name, summary, kind: Kind::Subscription, side: Side::Server, params, result, rest }
}

/// `verb path` on the REST façade.
pub(super) const fn rest(verb: Verb, path: &'static str) -> Option<Rest> {
    Some(Rest { verb, path })
}

#[cfg(test)]
mod tests;
