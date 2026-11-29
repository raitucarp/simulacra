//! Methods the server answers itself, without the UI thread.

use super::Dispatcher;
use crate::devapi::catalogue::{methods, API_VERSION};
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::events::{bus, EVENT_KINDS};
use crate::devapi::params::Params;
use crate::devapi::schema::MethodSpec;
use crate::devapi::{docs, limits, store};
use serde_json::{json, Value};

impl Dispatcher {
    pub(super) fn server_side(&self, spec: &'static MethodSpec, params: &Params) -> DevResult<Value> {
        match spec.name {
            "app.version" => Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "apiVersion": API_VERSION })),
            "app.capabilities" => Ok(self.capabilities()),
            "rpc.discover" => Ok(docs::openrpc()),
            "snapshot.get" => self.snapshot_get(params),
            "snapshot.list" => Ok(Value::from(self.snapshots.list())),
            "snapshot.delete" => {
                let id = params.req_str("id")?;
                match self.snapshots.remove(id) {
                    true => Ok(json!({ "ok": true, "message": format!("snapshot {id} deleted") })),
                    false => Err(DevError::not_found(format!("no snapshot `{id}`"))),
                }
            }
            "snapshot.compare" => self.snapshot_compare(params),
            "events.recent" => Ok(Value::from(bus().recent(params.i64("limit").unwrap_or(50).clamp(1, 200) as usize))),
            "events.subscribe" | "events.unsubscribe" => Err(DevError::new(
                ErrorKind::InvalidRequest,
                "subscriptions need a streaming session: /ws, the TCP port, GET /api/v1/events (Server-Sent Events) or a GraphQL subscription",
            )),
            other => Err(DevError::internal(format!("{other} has no server-side handler"))),
        }
    }

    /// `app.capabilities`.
    fn capabilities(&self) -> Value {
        let http = format!("http://127.0.0.1:{}", self.info.http_port);
        let ws = format!("ws://127.0.0.1:{}", self.info.http_port);
        let names: Vec<&str> = methods().iter().map(|spec| spec.name).collect();
        json!({
            "apiVersion": API_VERSION,
            "transports": {
                "rest": format!("{http}/api/v1"), "rpc": format!("{http}/rpc"), "graphql": format!("{http}/graphql"),
                "ws": format!("{ws}/ws"), "graphqlWs": format!("{ws}/graphql/ws"), "sse": format!("{http}/api/v1/events"),
                "tcp": self.info.tcp_port,
            },
            "snapshots": {
                "formats": ["png"], "supported": cfg!(any(target_os = "windows", target_os = "macos")),
                "kept": store::MAX_SNAPSHOTS, "keptBytes": store::MAX_BYTES,
            },
            "methods": names,
            "events": EVENT_KINDS,
            "limits": { "bodyBytes": limits::MAX_BODY_BYTES, "frameBytes": limits::MAX_FRAME_BYTES, "concurrentRequests": limits::MAX_CONCURRENT },
            "uptimeMs": self.info.started.elapsed().as_millis() as u64,
        })
    }
}
