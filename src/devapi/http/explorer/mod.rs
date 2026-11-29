//! The API explorer: one self-contained page (no CDN) for GraphQL queries and subscriptions,
//! JSON-RPC calls, REST reads and a window snapshot. It holds no data and reads the token from
//! the address's fragment (`#token=…`, never sent to a server) or asks for it. The page is
//! assembled from its markup, style and script, each kept in its own module.

mod markup;
mod script;
mod style;

use axum::http::{header, HeaderValue};
use axum::response::{Html, IntoResponse, Response};
use std::sync::OnceLock;

/// Content security policy of the page: its own inline script and style, this server only.
const CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src blob:; connect-src 'self' ws://127.0.0.1:* ws://localhost:*; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The whole page.
fn html() -> &'static str {
    static PAGE: OnceLock<String> = OnceLock::new();
    PAGE.get_or_init(|| {
        [markup::HEAD, "<style>", style::CSS, "</style>\n</head>\n", markup::BODY, "<script>", script::JS, "</script>\n</body>\n</html>\n"].concat()
    })
}

pub async fn page() -> Response {
    let mut response = Html(html()).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}
