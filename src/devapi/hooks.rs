//! Where the app reports events to developer API subscribers. Every hook compiles to nothing
//! without the `dev-api` feature and returns at once while no server runs.

/// A palette command ran (`key` is its wire key).
pub fn command_run(key: &str) {
    #[cfg(feature = "dev-api")]
    super::events::emit("command", serde_json::json!({ "key": key }));
    #[cfg(not(feature = "dev-api"))]
    let _ = key;
}

/// A toast of family `kind` was shown (through `AppView::toast`).
pub fn toast(kind: &str) {
    #[cfg(feature = "dev-api")]
    super::events::emit("toast", serde_json::json!({ "kind": kind }));
    #[cfg(not(feature = "dev-api"))]
    let _ = kind;
}
