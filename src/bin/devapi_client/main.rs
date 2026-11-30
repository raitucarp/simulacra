//! `devapi-client`: a command-line client of a running app's developer API (WS1, U1.11), in
//! Rust like the rest of the repository. It finds the app through its discovery file
//! (`dev-api.json` next to the database `SIMULACRA_DB_PATH` names) and speaks REST, JSON-RPC
//! over HTTP, WebSocket and raw TCP, and GraphQL.
//!
//! ```text
//! cargo run --features codegen --bin devapi-client -- smoke [--out <dir>] [--quit]
//! cargo run --features codegen --bin devapi-client -- rpc nav.go '{"tab":"review"}'
//! cargo run --features codegen --bin devapi-client -- snapshot out/rail.png --target left-sidebar --padding 8
//! ```
//!
//! Start the app first with the API on, e.g. in the background launch mode with a throwaway
//! profile: `SIMULACRA_DB_PATH=<dir>/simulacra.db SIMULACRA_WINDOW=background SIMULACRA_DEV_API=1`.

mod session;
mod smoke;
mod websocket;

use serde_json::{json, Value};
use simulacra::devapi::client::{discovery_path, DevApi, Result};
use std::path::PathBuf;
use std::time::Duration;

/// How long to wait for the app to come up.
const DISCOVERY_TIMEOUT: Duration = Duration::from_secs(90);

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(err) = run(&args).await {
        eprintln!("devapi-client: {err}");
        std::process::exit(1);
    }
}

async fn run(args: &[String]) -> Result<()> {
    let api = DevApi::discover(&discovery_path(), DISCOVERY_TIMEOUT).await?;
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|at| args.get(at + 1)).cloned();
    match args.first().map(String::as_str) {
        Some("smoke") => {
            let out = flag("--out").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("dev-api-smoke"));
            smoke::run(&api, &out, args.iter().any(|a| a == "--quit")).await
        }
        Some("rpc") => {
            let method = args.get(1).ok_or("rpc <method> [params as JSON]")?;
            let params: Value = args.get(2).map(|text| serde_json::from_str(text)).transpose()?.unwrap_or(Value::Null);
            println!("{}", serde_json::to_string_pretty(&api.rpc(method, params).await?)?);
            Ok(())
        }
        Some("snapshot") => {
            let file = PathBuf::from(args.get(1).ok_or("snapshot <file.png> [--target <selector>] [--padding <px>]")?);
            let mut params = json!({});
            if let Some(target) = flag("--target") {
                params["target"] = Value::from(target);
            }
            if let Some(padding) = flag("--padding").and_then(|p| p.parse::<f64>().ok()) {
                params["padding"] = Value::from(padding);
            }
            let meta = api.save_snapshot(&file, &flag("--window").unwrap_or_else(|| "main".into()), params).await?;
            println!("{}x{} {} -> {}", meta["width"], meta["height"], meta["sha256"], file.display());
            Ok(())
        }
        _ => Err("usage: devapi-client smoke [--out <dir>] [--quit] | rpc <method> [params] | snapshot <file> [--target <selector>]".into()),
    }
}
