//! The developer API's type language. Every method's parameters and result are described once,
//! here, and rendered from that one description as JSON Schema (OpenAPI and OpenRPC) and as
//! GraphQL types, so the façades cannot drift apart.

mod json_schema;
mod types;

pub use json_schema::{components, field_schema, object_schema, ty_schema};
pub use types::{type_def, TYPES};

/// The type of a parameter, a result or an object field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Str,
    Int,
    Float,
    Bool,
    /// Any JSON value (the GraphQL `JSON` scalar).
    Json,
    /// One of the named object types in [`TYPES`].
    Obj(&'static str),
    /// A list of another type.
    List(&'static Ty),
}

/// One named, documented parameter or object field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    pub ty: Ty,
    pub required: bool,
    pub doc: &'static str,
}

/// A required field.
pub const fn req(name: &'static str, ty: Ty, doc: &'static str) -> Field {
    Field { name, ty, required: true, doc }
}

/// An optional field.
pub const fn opt(name: &'static str, ty: Ty, doc: &'static str) -> Field {
    Field { name, ty, required: false, doc }
}

/// A named object type (an `Element`, a `Snapshot`…).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeDef {
    pub name: &'static str,
    pub doc: &'static str,
    pub fields: &'static [Field],
}

/// Whether a method reads, changes or streams (the GraphQL root type it lives on).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Query,
    Mutation,
    Subscription,
}

/// Where a method runs: on the server's own threads, or on the app's main (UI) thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Server,
    Main,
}

/// An HTTP verb of the REST façade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verb {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Verb {
    /// Upper-case name (`GET`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// The REST resource and verb that reach a method (paths are relative to `/api/v1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rest {
    pub verb: Verb,
    pub path: &'static str,
}

/// One method of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodSpec {
    /// JSON-RPC name (`snapshot.element`).
    pub name: &'static str,
    pub summary: &'static str,
    pub kind: Kind,
    pub side: Side,
    pub params: &'static [Field],
    pub result: Ty,
    /// `None` for methods bound to a streaming session (WebSocket or TCP).
    pub rest: Option<Rest>,
}

impl MethodSpec {
    /// GraphQL field name: the dotted, snake-case name in lower camel case
    /// (`input.double_click` → `inputDoubleClick`).
    pub fn graphql_name(&self) -> String {
        let mut out = String::with_capacity(self.name.len());
        let mut upper = false;
        for c in self.name.chars() {
            if c == '.' || c == '_' {
                upper = true;
            } else if upper {
                out.extend(c.to_uppercase());
                upper = false;
            } else {
                out.push(c);
            }
        }
        out
    }

    /// The parameter called `name`.
    pub fn param(&self, name: &str) -> Option<&'static Field> {
        self.params.iter().find(|field| field.name == name)
    }
}
