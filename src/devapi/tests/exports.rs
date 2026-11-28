//! The reference copies in `docs/public/dev-api/` match what the server serves. Set
//! `SIMULACRA_UPDATE_DEV_API_DOCS=1` to rewrite them after changing the catalogue:
//! `SIMULACRA_UPDATE_DEV_API_DOCS=1 cargo test --lib devapi::tests::exports`.

use crate::devapi::docs::{openapi, openrpc};
use crate::devapi::graphql::{schema, sdl_of};
use crate::devapi::testing::dispatcher;
use std::path::Path;

const UPDATE_ENV: &str = "SIMULACRA_UPDATE_DEV_API_DOCS";
/// Served by the docs site as static files (JSON under `docs/content` would be read as page metadata).
const REFERENCE_DIR: &str = "docs/public/dev-api";

fn check(file: &str, generated: String) {
    let path = Path::new(REFERENCE_DIR).join(file);
    if std::env::var_os(UPDATE_ENV).is_some() {
        std::fs::write(&path, &generated).expect("the reference copy is written");
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(stored == generated, "{} is stale; run `{UPDATE_ENV}=1 cargo test --lib devapi::tests::exports`", path.display());
}

fn pretty(value: &serde_json::Value) -> String {
    serde_json::to_string_pretty(value).expect("JSON") + "\n"
}

#[test]
fn the_graphql_sdl_copy_is_current() {
    check("dev-api.graphql", sdl_of(&schema(dispatcher())));
}

#[test]
fn the_openapi_copy_is_current() {
    check("dev-api.openapi.json", pretty(&openapi()));
}

#[test]
fn the_openrpc_copy_is_current() {
    check("dev-api.openrpc.json", pretty(&openrpc()));
}
