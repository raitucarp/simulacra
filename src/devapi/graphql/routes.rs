//! GraphQL over HTTP (`POST /graphql`, single or batched; `GET /graphql?query=` for queries
//! only), the SDL, and `graphql-transport-ws` subscriptions at `/graphql/ws`, where a client
//! without an `Authorization` header sends the token in `connection_init` (`{token}` or
//! `{Authorization: "Bearer …"}`).

use crate::devapi::error::{DevError, ErrorKind};
use crate::devapi::http::{problem_response, ApiError, Http, JsonBody};
use crate::devapi::token;
use async_graphql::http::ALL_WEBSOCKET_PROTOCOLS;
use async_graphql::parser::types::{DocumentOperations, OperationType};
use async_graphql::{BatchRequest, BatchResponse, Data, Request as GqlRequest};
use async_graphql_axum::{GraphQLProtocol, GraphQLWebSocket};
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::Value;
use std::collections::HashMap;

pub async fn http_post(State(http): State<Http>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    let batch: BatchRequest = serde_json::from_value(body).map_err(|err| DevError::new(ErrorKind::InvalidRequest, format!("not a GraphQL request: {err}")))?;
    let reply = match batch {
        BatchRequest::Single(request) => BatchResponse::Single(http.schema.execute(request).await),
        BatchRequest::Batch(requests) => {
            let mut replies = Vec::with_capacity(requests.len());
            for request in requests {
                replies.push(http.schema.execute(request).await);
            }
            BatchResponse::Batch(replies)
        }
    };
    Ok(Json(reply).into_response())
}

/// `GET /graphql`: the explorer page for a browser, else a query from the query string.
pub async fn http_get(State(http): State<Http>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let Some(text) = query.get("query") else {
        let browser = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("text/html"));
        return Ok(if browser { crate::devapi::http::explorer_page().await } else { problem_response(&DevError::invalid_params("pass `query`")) });
    };
    if !only_queries(text) {
        return Err(DevError::new(ErrorKind::InvalidRequest, "GET runs queries only; POST mutations").into());
    }
    let mut request = GqlRequest::new(text.clone());
    if let Some(variables) = query.get("variables") {
        let variables: Value = serde_json::from_str(variables).map_err(|err| DevError::invalid_params(format!("`variables`: {err}")))?;
        request = request.variables(async_graphql::Variables::from_json(variables));
    }
    if let Some(name) = query.get("operationName") {
        request = request.operation_name(name.clone());
    }
    Ok(Json(http.schema.execute(request).await).into_response())
}

/// Whether every operation of `text` is a query (unparsable text is left to the executor).
fn only_queries(text: &str) -> bool {
    let Ok(document) = async_graphql::parser::parse_query(text) else { return true };
    match document.operations {
        DocumentOperations::Single(operation) => operation.node.ty == OperationType::Query,
        DocumentOperations::Multiple(operations) => operations.values().all(|operation| operation.node.ty == OperationType::Query),
    }
}

/// `GET /graphql/schema.graphql`.
pub async fn sdl(State(http): State<Http>) -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], super::sdl_of(&http.schema)).into_response()
}

pub async fn ws_upgrade(State(http): State<Http>, headers: HeaderMap, protocol: GraphQLProtocol, upgrade: WebSocketUpgrade) -> Response {
    let header_ok = crate::devapi::http::authorized(&headers, &http.token);
    let schema = http.schema.clone();
    let expected = http.token.clone();
    upgrade.protocols(ALL_WEBSOCKET_PROTOCOLS).on_upgrade(move |socket| {
        GraphQLWebSocket::new(socket, schema, protocol)
            .on_connection_init(move |payload| async move {
                if header_ok || payload_token(&payload).is_some_and(|given| token::matches(&expected, given)) {
                    Ok(Data::default())
                } else {
                    Err(async_graphql::Error::new("unauthorized: send {\"token\": \"…\"} in connection_init"))
                }
            })
            .serve()
    })
}

/// The token of a `connection_init` payload.
fn payload_token(payload: &Value) -> Option<&str> {
    let direct = payload.get("token").and_then(Value::as_str);
    let header = ["Authorization", "authorization"].iter().find_map(|key| payload.get(*key).and_then(Value::as_str)).and_then(token::from_bearer);
    direct.or(header)
}
