//! Character references (`&gt;`, `&#8594;`).

/// The named references the docs may use.
const NAMED: &[(&str, &str)] = &[
    ("amp", "&"), ("lt", "<"), ("gt", ">"), ("quot", "\""), ("apos", "'"), ("nbsp", "\u{a0}"), ("hellip", "…"), ("mdash", "—"),
    ("ndash", "–"), ("rarr", "→"), ("larr", "←"), ("times", "×"), ("copy", "©"), ("lbrace", "{"), ("rbrace", "}"),
];
/// Longest reference looked for, between `&` and `;`.
const MAX_LEN: usize = 8;

/// The text of the reference at the start of `text` (which begins with `&`) and its length.
pub fn entity(text: &str) -> Option<(String, usize)> {
    let rest = text.strip_prefix('&')?;
    let end = rest.find(';').filter(|end| (1..=MAX_LEN).contains(end))?;
    let name = &rest[..end];
    let length = end + 2;
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return Some((char::from_u32(code)?.to_string(), length));
    }
    NAMED.iter().find(|(known, _)| *known == name).map(|(_, value)| (value.to_string(), length))
}

/// `text` with its references replaced.
pub fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (value, length) = entity(rest).unwrap_or_else(|| ("&".to_string(), 1));
        out.push_str(&value);
        rest = &rest[length..];
    }
    out.push_str(rest);
    out
}
