use crate::devapi::graphql::{schema, sdl_of};
use crate::devapi::testing::{app, dispatcher, json_of, request, send};
use serde_json::json;

#[tokio::test]
async fn queries_resolve_typed_objects_through_the_dispatcher() {
    let query = json!({ "query": "{ appVersion { version apiVersion } snapshotList { id } }" });
    let (status, _, body) = send(app(), request("POST", "/graphql", Some(query))).await;
    assert_eq!(status, 200);
    let reply = json_of(&body);
    assert_eq!(reply["data"]["appVersion"]["apiVersion"], "1.0");
    assert_eq!(reply["data"]["snapshotList"], json!([]));
}

#[tokio::test]
async fn mutations_take_arguments_and_errors_carry_codes() {
    let mutation = json!({ "query": "mutation { snapshotWindow(window: \"main\") { width height sha256 url } }" });
    let (_, _, body) = send(app(), request("POST", "/graphql", Some(mutation))).await;
    let snapshot = &json_of(&body)["data"]["snapshotWindow"];
    assert_eq!((snapshot["width"].clone(), snapshot["height"].clone()), (json!(8), json!(6)));
    let failing = json!({ "query": "{ postsGet(id: \"missing\") { id } }" });
    let (_, _, body) = send(app(), request("POST", "/graphql", Some(failing))).await;
    let error = &json_of(&body)["errors"][0];
    assert_eq!(error["extensions"]["code"], -32004);
    assert_eq!(error["extensions"]["status"], 404);
}

#[tokio::test]
async fn batches_and_get_queries_work_but_get_refuses_mutations() {
    let batch = json!([{ "query": "{ appVersion { version } }" }, { "query": "{ appCapabilities { apiVersion } }" }]);
    let (_, _, body) = send(app(), request("POST", "/graphql", Some(batch))).await;
    assert_eq!(json_of(&body).as_array().map(Vec::len), Some(2));
    let (status, _, body) = send(app(), request("GET", "/graphql?query=%7BappVersion%7Bversion%7D%7D", None)).await;
    assert_eq!(status, 200);
    assert_eq!(json_of(&body)["data"]["appVersion"]["version"], env!("CARGO_PKG_VERSION"));
    let (status, _, _) = send(app(), request("GET", "/graphql?query=mutation%7BappQuit%7Bok%7D%7D", None)).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn the_sdl_is_served_and_lists_the_roots() {
    let (status, _, body) = send(app(), request("GET", "/graphql/schema.graphql", None)).await;
    assert_eq!(status, 200);
    let sdl = String::from_utf8_lossy(&body).to_string();
    assert_eq!(sdl, sdl_of(&schema(dispatcher())));
    for needle in ["type Query", "type Mutation", "type Subscription", "eventsSubscribe", "type Element", "scalar JSON"] {
        assert!(sdl.contains(needle), "the SDL lacks {needle}");
    }
}
