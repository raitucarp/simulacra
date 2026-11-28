//! Event subscriptions of a streaming session: each forwards the bus's events of the wanted
//! kinds as `events.event` notifications until it is ended or the session closes.

use super::{notification, Session, EVENT_NOTIFICATION};
use crate::devapi::catalogue::method;
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::events::{bus, wanted};
use crate::devapi::params::Params;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;

impl Session {
    /// `events.subscribe {kinds}`.
    pub(super) fn subscribe(&mut self, params: Value) -> DevResult<Value> {
        let spec = method("events.subscribe").ok_or_else(|| DevError::internal("events.subscribe is not catalogued"))?;
        let kinds = Params::parse(spec, params)?.strs("kinds");
        let Some(notify) = self.notify.clone() else {
            return Err(DevError::internal("no notification channel"));
        };
        self.next_subscription += 1;
        let id = format!("sub-{}", self.next_subscription);
        let mut events = bus().subscribe();
        let (sub, filter) = (id.clone(), kinds.clone());
        let task = tokio::spawn(async move {
            loop {
                match events.recv().await {
                    Ok(event) if wanted(&event, &filter) => {
                        let params = json!({ "subscription": sub, "event": event });
                        if notify.send(notification(EVENT_NOTIFICATION, params)).is_err() {
                            break;
                        }
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => break,
                }
            }
        });
        self.subscriptions.insert(id.clone(), task);
        Ok(json!({ "subscription": id, "kinds": kinds }))
    }

    /// `events.unsubscribe {subscription}`.
    pub(super) fn unsubscribe(&mut self, params: Value) -> DevResult<Value> {
        let spec = method("events.unsubscribe").ok_or_else(|| DevError::internal("events.unsubscribe is not catalogued"))?;
        let params = Params::parse(spec, params)?;
        let id = params.req_str("subscription")?;
        let task = self.subscriptions.remove(id).ok_or_else(|| DevError::not_found(format!("no subscription `{id}`")))?;
        task.abort();
        Ok(json!({ "ok": true, "message": format!("{id} ended") }))
    }
}
