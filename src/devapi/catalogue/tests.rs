use super::*;
use crate::devapi::schema::{type_def, Ty, TYPES};
use std::collections::HashSet;

fn named_types(ty: Ty, out: &mut Vec<&'static str>) {
    match ty {
        Ty::Obj(name) => out.push(name),
        Ty::List(item) => named_types(*item, out),
        _ => {}
    }
}

#[test]
fn method_and_graphql_names_are_unique() {
    let names: HashSet<&str> = methods().iter().map(|spec| spec.name).collect();
    assert_eq!(names.len(), methods().len(), "duplicate method names");
    let fields: HashSet<String> = methods().iter().map(|spec| spec.graphql_name()).collect();
    assert_eq!(fields.len(), methods().len(), "two methods share a GraphQL field name");
    assert!(methods().len() >= 45, "the catalogue lists {} methods", methods().len());
}

#[test]
fn graphql_names_are_lower_camel_case() {
    let spec = method("input.double_click").expect("catalogued");
    assert_eq!(spec.graphql_name(), "inputDoubleClick");
    assert_eq!(method("app.info").map(|s| s.graphql_name()).as_deref(), Some("appInfo"));
}

#[test]
fn every_referenced_object_type_exists() {
    let mut names = Vec::new();
    for spec in methods() {
        named_types(spec.result, &mut names);
        spec.params.iter().for_each(|field| named_types(field.ty, &mut names));
    }
    TYPES.iter().flat_map(|def| def.fields).for_each(|field| named_types(field.ty, &mut names));
    for name in names {
        assert!(type_def(name).is_some(), "no object type {name}");
    }
}

#[test]
fn rest_path_parameters_are_method_parameters() {
    for spec in methods() {
        let Some(rest) = spec.rest else { continue };
        assert!(rest.path.starts_with('/'), "{}: {}", spec.name, rest.path);
        for name in crate::devapi::docs::openapi_path_params(rest.path) {
            assert!(spec.param(name).is_some(), "{} has no parameter for {{{name}}} of {}", spec.name, rest.path);
        }
        let mut seen = HashSet::new();
        assert!(spec.params.iter().all(|field| seen.insert(field.name)), "{} repeats a parameter", spec.name);
    }
}

#[test]
fn only_session_methods_lack_a_rest_route() {
    let without: Vec<&str> = methods().iter().filter(|spec| spec.rest.is_none()).map(|spec| spec.name).collect();
    assert_eq!(without, ["events.unsubscribe"]);
}
