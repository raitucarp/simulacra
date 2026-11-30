//! `smoke`: every transport against a running app, a window and an element snapshot, the UI
//! dump compared with itself, the security refusals, and optionally `app.quit`.

use simulacra::devapi::client::{DevApi, Result};
use super::session::Session;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Runs every check, printing one line each; fails when any check failed.
pub async fn run(api: &DevApi, out: &Path, quit: bool) -> Result<()> {
    println!("Simulacra developer API at {} (pid {}), TCP {:?}", api.http, api.pid, api.tcp_port);
    ready(api).await?;
    let mut failed = 0;
    let mut report = |name: &str, result: Result<String>| match result {
        Ok(detail) => println!("ok   {name}: {detail}"),
        Err(err) => {
            failed += 1;
            println!("FAIL {name}: {err}");
        }
    };
    report("REST app and windows", rest(api).await);
    report("JSON-RPC batch over HTTP", rpc_batch(api).await);
    report("GraphQL query", graphql(api).await);
    report("WebSocket session with a navigation event", websocket(api).await);
    report("TCP JSON-RPC (newline framing)", tcp(api, false).await);
    report("TCP JSON-RPC (Content-Length framing)", tcp(api, true).await);
    report("window snapshot", window_snapshot(api, out).await);
    report("element snapshot", element_snapshot(api, out).await);
    report("UI dump compared with itself", dump(api).await);
    report("security refusals", refusals(api).await);
    if quit {
        report("app.quit", api.rpc("app.quit", Value::Null).await.map(|ack| ack.to_string()));
    }
    match failed {
        0 => Ok(()),
        n => Err(format!("{n} checks failed").into()),
    }
}

/// Waits until the splash has closed (the main window is the only one) and the UI settled.
async fn ready(api: &DevApi) -> Result<()> {
    for _ in 0..120 {
        let windows = api.rpc("windows.list", Value::Null).await?;
        if windows.as_array().is_some_and(|w| w.len() == 1 && w[0]["id"] == "main") {
            api.rpc("wait.idle", json!({ "timeoutMs": 10000 })).await?;
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Err("the main window never came up".into())
}

async fn rest(api: &DevApi) -> Result<String> {
    let app = api.get("/api/v1/app").await?.json();
    let windows = api.get("/api/v1/windows").await?.json();
    let main = windows.as_array().and_then(|w| w.iter().find(|w| w["id"] == "main")).ok_or("no main window")?;
    Ok(format!("{} {} on {}; main {}x{} @{}", app["name"], app["version"], app["os"], main["viewport"]["width"], main["viewport"]["height"], main["scaleFactor"]))
}

async fn rpc_batch(api: &DevApi) -> Result<String> {
    let replies = api.rpc_batch(&[("app.version", Value::Null), ("ui.find", json!({ "role": "button", "visibleOnly": true }))]).await?;
    let buttons = replies[1]["result"].as_array().ok_or("no elements")?.len();
    Ok(format!("api {}, {buttons} visible buttons", replies[0]["result"]["apiVersion"]))
}

async fn graphql(api: &DevApi) -> Result<String> {
    let data = api.graphql("{ appInfo { name locale } navCurrent { tab } windowsGet(window: \"main\") { scaleFactor } }").await?;
    Ok(format!("{} {}, tab {}", data["appInfo"]["name"], data["appInfo"]["locale"], data["navCurrent"]["tab"]))
}

async fn websocket(api: &DevApi) -> Result<String> {
    let mut ws = Session::ws(api.authority(), &api.token).await?;
    ws.call("events.subscribe", json!({ "kinds": ["navigation"] })).await?;
    ws.call("nav.go", json!({ "tab": "review" })).await?;
    let event = ws.notification(Duration::from_secs(5), |note| note["params"]["event"]["kind"] == "navigation").await.ok_or("no navigation event")?;
    ws.call("nav.go", json!({ "tab": "timeline" })).await?;
    let data = &event["params"]["event"]["data"];
    Ok(format!("{} -> {}", data["from"]["tab"], data["to"]["tab"]))
}

async fn tcp(api: &DevApi, content_length: bool) -> Result<String> {
    let mut tcp = Session::tcp(api.tcp_port.ok_or("the TCP listener is off")?, content_length, &api.token).await?;
    let health = tcp.call("app.health", Value::Null).await?;
    Ok(format!("UI thread round trip {} ms", health["mainThreadMs"]))
}

async fn window_snapshot(api: &DevApi, out: &Path) -> Result<String> {
    let file = out.join("window.png");
    let meta = api.save_snapshot(&file, "main", json!({ "wait": "idle" })).await?;
    Ok(format!("{}x{} {} -> {}", meta["width"], meta["height"], meta["sha256"], file.display()))
}

async fn element_snapshot(api: &DevApi, out: &Path) -> Result<String> {
    let buttons = api.rpc("ui.find", json!({ "role": "button", "visibleOnly": true })).await?;
    let buttons = buttons.as_array().ok_or("no elements")?;
    let target = buttons.iter().find(|b| b["bounds"]["width"].as_f64().unwrap_or(0.0) > 40.0).or(buttons.first()).ok_or("no visible button")?;
    let file = out.join("element.png");
    let meta = api.save_snapshot(&file, "main", json!({ "target": target["path"], "padding": 6 })).await?;
    Ok(format!("{} {}x{} -> {}", target["id"], meta["width"], meta["height"], file.display()))
}

async fn dump(api: &DevApi) -> Result<String> {
    let expected = api.rpc("ui.dump", Value::Null).await?;
    let diff = api.rpc("ui.diff", json!({ "expected": expected, "tolerance": 1 })).await?;
    Ok(format!("{} elements, equal={} {}", expected["elements"].as_array().map_or(0, Vec::len), diff["equal"], diff["summary"]))
}

/// A wrong token, a foreign `Host` and a browser `Origin` are each refused.
async fn refusals(api: &DevApi) -> Result<String> {
    let host = api.authority().to_string();
    let wrong_token = raw_status(&host, &format!("Host: {host}\r\nAuthorization: Bearer wrong")).await?;
    let foreign_host = raw_status(&host, &format!("Host: evil.example\r\nAuthorization: Bearer {}", api.token)).await?;
    let origin = raw_status(&host, &format!("Host: {host}\r\nOrigin: https://example.com\r\nAuthorization: Bearer {}", api.token)).await?;
    if (wrong_token, foreign_host, origin) != (401, 403, 403) {
        return Err(format!("expected 401/403/403, got {wrong_token}/{foreign_host}/{origin}").into());
    }
    Ok("wrong token 401, foreign Host 403, browser Origin 403".into())
}

/// The status of `GET /api/v1/app` sent with exactly `headers` (HTTP clients fix `Host`).
async fn raw_status(authority: &str, headers: &str) -> Result<u16> {
    let mut stream = tokio::net::TcpStream::connect(authority).await?;
    stream.write_all(format!("GET /api/v1/app HTTP/1.1\r\n{headers}\r\nConnection: close\r\n\r\n").as_bytes()).await?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).await?;
    let line = String::from_utf8_lossy(&reply).lines().next().unwrap_or_default().to_string();
    let status = line.split_whitespace().nth(1).and_then(|code| code.parse().ok());
    status.ok_or_else(|| format!("no status in {line:?}").into())
}
