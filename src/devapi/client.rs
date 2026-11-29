//! A client of a running app's API (codegen builds: `devapi-client` and `docs-capture`):
//! discovery, REST, JSON-RPC over HTTP, GraphQL and snapshots.

use serde_json::{json, Value};
use crate::devapi::config::DISCOVERY_FILE;
use crate::storage::db::location::{resolve_db_path, Platform};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A boxed error with a message.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// A reply of the REST façade.
pub struct Reply {
    pub status: u16,
    pub headers: reqwest::header::HeaderMap,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

/// A connection to a running app's developer API.
pub struct DevApi {
    pub http: String,
    pub token: String,
    pub tcp_port: Option<u16>,
    pub pid: u64,
    client: reqwest::Client,
}

/// A JSON-RPC request (`params` left out when null: the protocol wants a structured value).
pub fn request(id: u64, method: &str, params: &Value) -> Value {
    let mut request = json!({ "jsonrpc": "2.0", "id": id, "method": method });
    if !params.is_null() {
        request["params"] = params.clone();
    }
    request
}

/// The discovery file of the database `SIMULACRA_DB_PATH` (or the default one) names.
pub fn discovery_path() -> PathBuf {
    let database = resolve_db_path(&|key| std::env::var(key).ok(), Platform::current(), "simulacra.db");
    database.parent().unwrap_or(Path::new(".")).join(DISCOVERY_FILE)
}

impl DevApi {
    /// Waits up to `timeout` for a discovery file whose server answers, and connects to it.
    pub async fn discover(path: &Path, timeout: Duration) -> Result<Self> {
        let until = Instant::now() + timeout;
        loop {
            if let Some(api) = Self::read(path).await {
                if api.get("/api/v1/health").await.is_ok_and(|reply| reply.status == 200) {
                    return Ok(api);
                }
            }
            if Instant::now() > until {
                return Err(format!("no running Simulacra developer API ({})", path.display()).into());
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    async fn read(path: &Path) -> Option<Self> {
        let doc: Value = serde_json::from_str(&tokio::fs::read_to_string(path).await.ok()?).ok()?;
        let http = doc.get("http")?.as_str()?.trim_end_matches('/').to_string();
        let token = doc.get("token")?.as_str()?.to_string();
        let tcp_port = doc.get("tcp").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok());
        let pid = doc.get("pid").and_then(Value::as_u64).unwrap_or_default();
        Some(Self { http, token, tcp_port, pid, client: reqwest::Client::new() })
    }

    /// The `host:port` of the HTTP server.
    pub fn authority(&self) -> &str {
        self.http.trim_start_matches("http://")
    }

    /// A REST call: `route` is a path (`/api/v1/…`, `/graphql`…); errors are replies too.
    pub async fn rest(&self, method: reqwest::Method, route: &str, body: Option<&Value>, accept: &str) -> Result<Reply> {
        let mut request = self.client.request(method, format!("{}{route}", self.http)).bearer_auth(&self.token).header("Accept", accept);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await?;
        let (status, headers) = (response.status().as_u16(), response.headers().clone());
        Ok(Reply { status, headers, body: response.bytes().await?.to_vec() })
    }

    pub async fn get(&self, route: &str) -> Result<Reply> {
        self.rest(reqwest::Method::GET, route, None, "application/json").await
    }

    /// JSON-RPC over HTTP: a batch of `(method, params)`; the replies in request order.
    pub async fn rpc_batch(&self, calls: &[(&str, Value)]) -> Result<Vec<Value>> {
        let batch: Vec<Value> = calls.iter().enumerate().map(|(id, (method, params))| request(id as u64, method, params)).collect();
        let replies = self.rest(reqwest::Method::POST, "/rpc", Some(&Value::from(batch)), "application/json").await?.json();
        let replies = replies.as_array().cloned().unwrap_or_default();
        Ok((0..calls.len()).map(|id| replies.iter().find(|r| r["id"] == id).cloned().unwrap_or(Value::Null)).collect())
    }

    /// One JSON-RPC call over HTTP; its error becomes an `Err`.
    pub async fn rpc(&self, method: &str, params: Value) -> Result<Value> {
        let reply = self.rpc_batch(&[(method, params)]).await?.remove(0);
        match reply.get("error") {
            Some(error) => Err(format!("{method}: {error}").into()),
            None => Ok(reply["result"].clone()),
        }
    }

    /// A GraphQL query or mutation; GraphQL errors become an `Err`.
    pub async fn graphql(&self, query: &str) -> Result<Value> {
        let reply = self.rest(reqwest::Method::POST, "/graphql", Some(&json!({ "query": query })), "application/json").await?.json();
        match reply.get("errors") {
            Some(errors) => Err(format!("GraphQL: {errors}").into()),
            None => Ok(reply["data"].clone()),
        }
    }

    /// Captures (the window, or the element / region `params` names) and writes the PNG to `file`.
    pub async fn save_snapshot(&self, file: &Path, window: &str, params: Value) -> Result<Value> {
        let created = self.rest(reqwest::Method::POST, &format!("/api/v1/windows/{window}/snapshots"), Some(&params), "application/json").await?;
        if created.status != 201 {
            return Err(format!("snapshot failed ({}): {}", created.status, String::from_utf8_lossy(&created.body)).into());
        }
        let location = created.headers.get("location").and_then(|v| v.to_str().ok()).ok_or("no Location header")?.to_string();
        let png = self.rest(reqwest::Method::GET, &location, None, "image/png").await?;
        if let Some(dir) = file.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        tokio::fs::write(file, &png.body).await?;
        Ok(created.json())
    }
}
