//! The verbs each path answers, for `OPTIONS` and the `Allow` header of a `405`: REST routes
//! come from the catalogue, the other endpoints are listed here.

use crate::devapi::catalogue::methods;

/// Endpoints outside the catalogue's REST routes.
const OTHER: &[(&str, &[&str])] = &[
    ("/", &["GET"]),
    ("/api/v1", &["GET"]),
    ("/api/v1/openapi.json", &["GET"]),
    ("/rpc", &["POST"]),
    ("/ws", &["GET"]),
    ("/graphql", &["GET", "POST"]),
    ("/graphql/ws", &["GET"]),
    ("/graphql/schema.graphql", &["GET"]),
    ("/explorer", &["GET"]),
];

/// Whether `path` fits `template` (`{name}` takes one segment; a final `{path}` takes the rest).
fn fits(template: &str, path: &str) -> bool {
    let (want, have): (Vec<&str>, Vec<&str>) = (template.split('/').collect(), path.split('/').collect());
    for (at, segment) in want.iter().enumerate() {
        if *segment == "{path}" && at == want.len() - 1 {
            return have.len() > at && have[at..].iter().all(|s| !s.is_empty());
        }
        match have.get(at) {
            Some(given) if segment.starts_with('{') => {
                if given.is_empty() {
                    return false;
                }
            }
            Some(given) if given == segment => {}
            _ => return false,
        }
    }
    want.len() == have.len()
}

/// The verbs `path` answers (empty for an unknown path), sorted, without `OPTIONS`.
pub fn allowed(path: &str) -> Vec<&'static str> {
    let path = path.trim_end_matches('/');
    let path = if path.is_empty() { "/" } else { path };
    let mut verbs: Vec<&'static str> = methods()
        .iter()
        .filter_map(|spec| spec.rest)
        .filter(|rest| fits(&format!("/api/v1{}", rest.path), path))
        .map(|rest| rest.verb.name())
        .chain(OTHER.iter().filter(|(route, _)| *route == path).flat_map(|(_, verbs)| verbs.iter().copied()))
        .collect();
    verbs.sort_unstable();
    verbs.dedup();
    verbs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbs_come_from_the_catalogue_and_the_endpoint_list() {
        assert_eq!(allowed("/api/v1/snapshots/snap-1"), ["DELETE", "GET"]);
        assert_eq!(allowed("/api/v1/windows/main"), ["GET", "PATCH"]);
        assert_eq!(allowed("/api/v1/windows/main/elements/a/b/c"), ["GET"]);
        assert_eq!(allowed("/graphql"), ["GET", "POST"]);
        assert!(allowed("/api/v1/nowhere").is_empty());
        assert!(allowed("/api/v1/windows//route").is_empty());
    }
}
