use super::*;
use crate::devapi::testing::{dispatcher, TOKEN};
use serde_json::json;

fn session(authenticated: bool) -> Session {
    Session::new(dispatcher(), Arc::from(TOKEN), authenticated, None)
}

async fn ask(session: &mut Session, text: &str) -> Value {
    session.handle_text(text).await.unwrap_or(Value::Null)
}

#[tokio::test]
async fn a_request_gets_its_result_with_its_id() {
    let mut s = session(true);
    let reply = ask(&mut s, r#"{"jsonrpc":"2.0","id":7,"method":"app.version"}"#).await;
    assert_eq!(reply["id"], 7);
    assert_eq!(reply["jsonrpc"], "2.0");
    assert_eq!(reply["result"]["version"], env!("CARGO_PKG_VERSION"));
    let reply = ask(&mut s, r#"{"jsonrpc":"2.0","id":"a","method":"ui.find","params":{"role":"button"}}"#).await;
    assert_eq!(reply["result"]["params"]["role"], "button");
}

#[tokio::test]
async fn positional_parameters_follow_the_catalogue_order() {
    let mut s = session(true);
    let reply = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"windows.get","params":["main"]}"#).await;
    assert_eq!(reply["result"]["params"]["window"], "main");
}

#[tokio::test]
async fn standard_error_codes() {
    let mut s = session(true);
    assert_eq!(ask(&mut s, "{not json").await["error"]["code"], -32700);
    assert_eq!(ask(&mut s, "[]").await["error"]["code"], -32600);
    assert_eq!(ask(&mut s, r#"{"id":1,"method":"app.version"}"#).await["error"]["code"], -32600);
    assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"app.version","params":3}"#).await["error"]["code"], -32600);
    assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"no.such"}"#).await["error"]["code"], -32601);
    let wrong_type = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"posts.list","params":{"limit":"ten"}}"#).await;
    assert_eq!(wrong_type["error"]["code"], -32602);
    let unknown = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"app.version","params":{"bogus":1}}"#).await;
    assert_eq!(unknown["error"]["code"], -32602);
    let missing = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"posts.get"}"#).await;
    assert_eq!(missing["error"]["code"], -32602);
    let not_found = ask(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"posts.get","params":{"id":"missing"}}"#).await;
    assert_eq!((not_found["id"].clone(), not_found["error"]["code"].clone()), (json!(2), json!(-32004)));
}

#[tokio::test]
async fn batches_answer_every_request_but_not_notifications() {
    let mut s = session(true);
    let batch = r#"[
        {"jsonrpc":"2.0","id":1,"method":"app.version"},
        {"jsonrpc":"2.0","method":"app.version"},
        {"jsonrpc":"2.0","id":2,"method":"no.such"},
        5
    ]"#;
    let reply = ask(&mut s, batch).await;
    let replies = reply.as_array().expect("a batch reply");
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["id"], 1);
    assert_eq!(replies[1]["error"]["code"], -32601);
    assert_eq!((replies[2]["id"].clone(), replies[2]["error"]["code"].clone()), (Value::Null, json!(-32600)));
    assert!(s.handle_text(r#"[{"jsonrpc":"2.0","method":"app.version"}]"#).await.is_none());
    assert!(s.handle_text(r#"{"jsonrpc":"2.0","method":"no.such"}"#).await.is_none(), "notifications never answer");
}

#[tokio::test]
async fn a_streaming_session_must_authenticate_first() {
    let mut s = session(false);
    assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"app.version"}"#).await["error"]["code"], -32001);
    assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"auth","params":{"token":"wrong"}}"#).await["error"]["code"], -32001);
    let ok = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":3,"method":"auth","params":["{TOKEN}"]}}"#)).await;
    assert_eq!(ok["result"]["ok"], true);
    assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":4,"method":"app.version"}"#).await["result"]["apiVersion"], "1.0");
}

#[tokio::test]
async fn repeated_wrong_tokens_close_the_session() {
    let mut s = session(false);
    for _ in 0..3 {
        let _ = s.handle_text(r#"{"jsonrpc":"2.0","id":1,"method":"auth","params":{"token":"nope"}}"#).await;
    }
    assert!(s.should_close());
}

#[tokio::test]
async fn subscriptions_deliver_events_as_notifications() {
    let (notify, mut notes) = tokio::sync::mpsc::unbounded_channel();
    let mut s = Session::new(dispatcher(), Arc::from(TOKEN), true, Some(notify));
    crate::devapi::events::bus().set_active(true);
    let sub = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"events.subscribe","params":{"kinds":["command"]}}"#).await;
    let id = sub["result"]["subscription"].as_str().expect("an id").to_string();
    crate::devapi::events::emit("navigation", json!({ "skipped": true }));
    crate::devapi::events::emit("command", json!({ "key": "go_review" }));
    let note = tokio::time::timeout(std::time::Duration::from_secs(2), notes.recv()).await.expect("in time").expect("a note");
    assert_eq!(note["method"], EVENT_NOTIFICATION);
    assert_eq!(note["params"]["subscription"], id.as_str());
    assert_eq!(note["params"]["event"]["data"]["key"], "go_review");
    let done = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":2,"method":"events.unsubscribe","params":{{"subscription":"{id}"}}}}"#)).await;
    assert_eq!(done["result"]["ok"], true);
}

#[tokio::test]
async fn plain_http_sessions_cannot_subscribe() {
    let mut s = session(true);
    let reply = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"events.subscribe"}"#).await;
    assert_eq!(reply["error"]["code"], -32600);
}
