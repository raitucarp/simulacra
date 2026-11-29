//! The API's machine-readable documents, generated from the catalogue: OpenRPC (`rpc.discover`,
//! `/api/v1/openrpc.json`) and OpenAPI 3.1 (`/api/v1/openapi.json`). The GraphQL SDL comes from
//! the generated schema. `docs/developer/dev-api/` keeps exported copies, checked
//! by a test.

mod openapi;
mod openrpc;

pub use openapi::{openapi, path_params as openapi_path_params};
pub use openrpc::openrpc;

/// Title of the API in every document.
pub const TITLE: &str = "Simulacra developer API";
/// What every document says the API is.
pub const DESCRIPTION: &str = "Developer-mode API of the Simulacra desktop app: window and element snapshots, the UI tree, \
input and waits, navigation, commands, settings and data. It listens on 127.0.0.1 only and needs the bearer token \
(Settings › Advanced › Developer mode, or the dev-api.json discovery file).";
