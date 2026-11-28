//! Between the type language, JSON and GraphQL: type references, arguments, field values,
//! object types and errors.

use crate::devapi::error::DevError;
use crate::devapi::schema::{Field as Param, MethodSpec, Ty, TypeDef};
use async_graphql::dynamic::{Field, FieldFuture, FieldValue, Object, ResolverContext, TypeRef};
use async_graphql::{ErrorExtensions, Value as GqlValue};
use serde_json::{Map, Value};

/// The GraphQL type of `ty` (nullable).
pub fn type_ref(ty: Ty) -> TypeRef {
    match ty {
        Ty::Str => TypeRef::named(TypeRef::STRING),
        Ty::Int => TypeRef::named(TypeRef::INT),
        Ty::Float => TypeRef::named(TypeRef::FLOAT),
        Ty::Bool => TypeRef::named(TypeRef::BOOLEAN),
        Ty::Json => TypeRef::named("JSON"),
        Ty::Obj(name) => TypeRef::named(name),
        Ty::List(item) => TypeRef::List(Box::new(type_ref(*item))),
    }
}

/// The GraphQL type of an argument: objects are passed as `JSON`; required ones are non-null.
pub fn arg_ref(param: &Param) -> TypeRef {
    let ty = match param.ty {
        Ty::Obj(_) => TypeRef::named("JSON"),
        other => type_ref(other),
    };
    if param.required {
        TypeRef::NonNull(Box::new(ty))
    } else {
        ty
    }
}

/// The arguments of a call as the JSON object the dispatcher takes.
pub fn args_json(ctx: &ResolverContext<'_>, spec: &MethodSpec) -> async_graphql::Result<Value> {
    let mut params = Map::new();
    for param in spec.params {
        if let Some(arg) = ctx.args.get(param.name).filter(|arg| !arg.is_null()) {
            params.insert(param.name.to_string(), arg.as_value().clone().into_json()?);
        }
    }
    Ok(Value::Object(params))
}

/// A JSON result as a field value of type `ty`.
pub fn to_field_value<'a>(value: Value, ty: Ty) -> Option<FieldValue<'a>> {
    match (ty, value) {
        (_, Value::Null) => None,
        (Ty::Obj(_), object) => Some(FieldValue::owned_any(object)),
        (Ty::List(item), Value::Array(items)) => Some(FieldValue::list(items.into_iter().map(|value| to_field_value(value, *item).unwrap_or(FieldValue::NULL)))),
        (_, scalar) => GqlValue::from_json(scalar).ok().map(FieldValue::value),
    }
}

/// An object type whose fields read the parent JSON object.
pub fn object_type(def: &'static TypeDef) -> Object {
    def.fields.iter().fold(Object::new(def.name).description(def.doc), |object, param| {
        let (name, ty) = (param.name, param.ty);
        let field = Field::new(name, type_ref(ty), move |ctx| {
            let value = ctx.parent_value.downcast_ref::<Value>().and_then(|parent| parent.get(name)).cloned().unwrap_or(Value::Null);
            FieldFuture::Value(to_field_value(value, ty))
        });
        object.field(field.description(param.doc))
    })
}

/// A dispatcher error as a GraphQL error with `code` (JSON-RPC), `status` (HTTP) and `type`.
pub fn gql_error(err: DevError) -> async_graphql::Error {
    let kind = err.kind;
    async_graphql::Error::new(err.message.clone()).extend_with(|_, extensions| {
        extensions.set("code", kind.rpc_code());
        extensions.set("status", kind.http_status());
        extensions.set("type", kind.slug());
        if let Some(data) = &err.data {
            if let Ok(data) = GqlValue::from_json(data.clone()) {
                extensions.set("data", data);
            }
        }
    })
}
