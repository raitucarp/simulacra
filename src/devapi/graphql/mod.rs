//! The GraphQL façade, generated from the catalogue: each query method is a `Query` field, each
//! mutation a `Mutation` field and `events.subscribe` the `Subscription` field, named in lower
//! camel case (`snapshot.element` → `snapshotElement`), with the catalogue's object types.
//! Every resolver goes through the shared dispatcher.

mod convert;
mod routes;

pub use routes::{http_get, http_post, sdl, ws_upgrade};

use super::catalogue::methods;
use super::dispatch::Dispatcher;
use super::events::{bus, wanted};
use super::params::Params;
use super::schema::{Kind, MethodSpec, TYPES};
use async_graphql::dynamic::{Field, FieldFuture, FieldValue, InputValue, Object, Scalar, Schema, Subscription, SubscriptionField, SubscriptionFieldFuture, TypeRef};
use convert::{arg_ref, args_json, gql_error, object_type, to_field_value, type_ref};
use futures_util::stream;
use std::sync::Arc;
use tokio::sync::broadcast::error::RecvError;

/// Deepest query accepted.
const MAX_DEPTH: usize = 16;
/// Most complex query accepted.
const MAX_COMPLEXITY: usize = 5000;

/// The schema, resolving through `dispatcher`.
pub fn schema(dispatcher: Arc<Dispatcher>) -> Schema {
    let mut query = Object::new("Query").description("Reads: the app, windows, the UI tree, snapshots, routes, commands and data.");
    let mut mutation = Object::new("Mutation").description("Changes: snapshots, input, waits, navigation, settings and data.");
    let mut subscription = Subscription::new("Subscription").description("Streams of app events.");
    for spec in methods().iter().filter(|spec| spec.rest.is_some()) {
        match spec.kind {
            Kind::Query => query = query.field(method_field(spec, dispatcher.clone())),
            Kind::Mutation => mutation = mutation.field(method_field(spec, dispatcher.clone())),
            Kind::Subscription => subscription = subscription.field(events_field(spec)),
        }
    }
    let json = Scalar::new("JSON").description("Any JSON value.");
    let builder = Schema::build("Query", Some("Mutation"), Some("Subscription")).register(json).register(query).register(mutation).register(subscription);
    let builder = TYPES.iter().fold(builder, |builder, def| builder.register(object_type(def)));
    builder.limit_depth(MAX_DEPTH).limit_complexity(MAX_COMPLEXITY).finish().expect("the catalogue describes a valid GraphQL schema")
}

/// The SDL of the schema (the dispatcher is never called to print it).
pub fn sdl_of(schema: &Schema) -> String {
    schema.sdl()
}

/// A query or mutation field calling `spec`.
fn method_field(spec: &'static MethodSpec, dispatcher: Arc<Dispatcher>) -> Field {
    let field = Field::new(spec.graphql_name(), type_ref(spec.result), move |ctx| {
        let dispatcher = dispatcher.clone();
        FieldFuture::new(async move {
            let params = Params::parse(spec, args_json(&ctx, spec)?).map_err(gql_error)?;
            let value = dispatcher.call_checked(spec, params).await.map_err(gql_error)?;
            Ok(to_field_value(value, spec.result))
        })
    });
    let field = field.description(format!("{} (`{}`)", spec.summary, spec.name));
    spec.params.iter().fold(field, |field, param| field.argument(InputValue::new(param.name, arg_ref(param)).description(param.doc)))
}

/// The `eventsSubscribe` field.
fn events_field(spec: &'static MethodSpec) -> SubscriptionField {
    let field = SubscriptionField::new(spec.graphql_name(), TypeRef::named_nn("Event"), move |ctx| {
        SubscriptionFieldFuture::new(async move {
            let kinds = Params::parse(spec, args_json(&ctx, spec)?).map_err(gql_error)?.strs("kinds");
            let receiver = bus().subscribe();
            Ok(stream::unfold((receiver, kinds), |(mut receiver, kinds)| async move {
                loop {
                    match receiver.recv().await {
                        Ok(event) if wanted(&event, &kinds) => return Some((Ok(FieldValue::owned_any(event)), (receiver, kinds))),
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return None,
                    }
                }
            }))
        })
    });
    let field = field.description(format!("{} (`{}`)", spec.summary, spec.name));
    spec.params.iter().fold(field, |field, param| field.argument(InputValue::new(param.name, arg_ref(param)).description(param.doc)))
}
