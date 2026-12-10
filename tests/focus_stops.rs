//! Keyboard reachability guard (U-24): a custom element (a `div()` chain, a row or chip helper,
//! a variable) that takes `.on_click(` must also be a tab stop, so Tab reaches it and Enter /
//! Space press it. The chain counts as one when it calls a stop marker anywhere: `pressable(`
//! (the shared primitive in `src/ui/components/keyboard_stop.rs`), `keyboard_stop(`,
//! `tab_stop_ring(`, `tab_index(` or `track_focus(`.
//!
//! Kit widgets (`Button::new`, menu items, list items...) bring their own focus and are skipped.
//!
//! Older code is allowed what it has today, file by file, in
//! `tests/fixtures/focus_stop_allowlist.txt` (`path count` per line). The count may only go
//! down: a file over its allowance fails (a new mouse-only control), and a file under it fails
//! too, asking to lower the number, so the list shrinks as surfaces are fixed.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const UI_ROOT: &str = "src/ui";
const ALLOWLIST: &str = "tests/fixtures/focus_stop_allowlist.txt";
const CLICK: &str = ".on_click(";
/// How far back a variable's closure or `let` is looked for, and how many shadowings are followed.
const VAR_LOOKBACK: usize = 400;
const MAX_HOPS: usize = 4;
/// Any of these in the chain makes the element a tab stop.
const STOP_MARKERS: &[&str] = &["pressable(", "keyboard_stop(", "tab_stop_ring(", "tab_index(", "track_focus(", "focus_tip("];
/// Chain roots that are kit widgets or plain data with their own focus handling.
const KIT_ROOTS: &[&str] = &[
    "Button::new", "icon_button", "MenuItem::new", "MenuItem::separator", "ListItem::new", "Link::new",
    "Checkbox::new", "Switch::new", "Radio::new", "Tab::new", "Toggle::new", "PopupMenuItem::new", "Kbd::new", "Notification::info",
    "Notification::new", "InteractiveText::new",
];

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b':' || byte == b'!'
}

/// Index of the `(` matching the `)` at `close`.
fn open_of(src: &[u8], close: usize) -> Option<usize> {
    let mut depth = 0usize;
    (0..=close).rev().find(|&i| {
        match src[i] {
            b')' | b']' => depth += 1,
            b'(' | b'[' => depth -= 1,
            _ => {}
        }
        depth == 0
    })
}

/// Index just past the `)` matching the `(` at `open`.
fn close_of(src: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    for (i, byte) in src.iter().enumerate().skip(open) {
        match byte {
            b'(' | b'[' => depth += 1,
            b')' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    src.len()
}

fn skip_space_back(src: &[u8], mut at: usize) -> usize {
    while at > 0 && src[at - 1].is_ascii_whitespace() {
        at -= 1;
    }
    at
}


/// The leftmost segment of the method chain ending at the `.` at `dot`: where it starts, its
/// name (`div`, `Button::new`, `selectable_row`, or a variable; `self.x()` counts as `x`) and
/// whether it is a variable rather than a call.
fn chain_root(src: &[u8], dot: usize) -> (usize, String, bool) {
    let mut at = dot;
    let mut segments: Vec<(usize, String, bool)> = Vec::new();
    loop {
        let mut end = skip_space_back(src, at);
        while end > 0 && src[end - 1] == b'?' {
            end -= 1;
        }
        let called = end > 0 && src[end - 1] == b')';
        let name_end = if called { open_of(src, end - 1).unwrap_or(0) } else { end };
        let mut start = name_end;
        while start > 0 && is_ident(src[start - 1]) {
            start -= 1;
        }
        if start == name_end {
            break; // a parenthesised or literal receiver
        }
        segments.push((start, String::from_utf8_lossy(&src[start..name_end]).to_string(), !called));
        let before = skip_space_back(src, start);
        if before == 0 || src[before - 1] != b'.' {
            break;
        }
        at = before - 1;
    }
    let start = segments.last().map_or(dot, |segment| segment.0);
    let root = match segments.as_slice() {
        [.., next, (_, name, _)] if name == "self" => next.clone(),
        [.., last] => last.clone(),
        [] => (dot, String::new(), false),
    };
    (start, root.1, root.2)
}

/// The root of what `var` holds at `before`: the chain its last `let` starts with (following
/// `match` / `if` into their first arm and shadowed variables back), or `kit` when it is the
/// button handed to a `tipped_icon_button` closure.
fn resolve_var(source: &str, var: &str, before: usize, hops: usize) -> Option<String> {
    let head = &source[..before];
    let closure = format!("|{var}|");
    if let Some(at) = head.rfind(&closure) {
        if before - at < VAR_LOOKBACK && head[..at].rfind("tipped_icon_button(").is_some_and(|call| at - call < VAR_LOOKBACK) {
            return Some("Button::new".to_string());
        }
    }
    let binding = [format!("let {var} = "), format!("let mut {var} = ")].into_iter().filter_map(|pattern| head.rfind(&pattern).map(|at| at + pattern.len())).max();
    let Some(binding) = binding else { return param_type(head, var).map(|ty| format!("{ty}::new")) };
    let mut rhs = source[binding..].trim_start();
    for keyword in ["match ", "if "] {
        if let Some(rest) = rhs.strip_prefix(keyword) {
            let arm = rest.find("=>").map(|at| at + 2).or_else(|| rest.find('{').map(|at| at + 1))?;
            rhs = rest[arm..].trim_start().trim_start_matches('{').trim_start();
        }
    }
    let name: String = rhs.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':').collect();
    let is_var = !rhs[name.len()..].starts_with('(');
    if is_var && hops > 0 && name != var {
        let at = source.len() - rhs.len();
        return resolve_var(source, &name, at, hops - 1).or(Some(name));
    }
    if is_var && name == var && hops > 0 {
        return resolve_var(source, var, binding - format!("let {var} = ").len(), hops - 1);
    }
    Some(name)
}

/// The type of the parameter `var` (`item: MenuItem` gives `MenuItem`), when `var` is one.
fn param_type(head: &str, var: &str) -> Option<String> {
    let at = head.rfind(&format!("{var}: "))? + var.len() + 2;
    let ty: String = head[at..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    (!ty.is_empty()).then_some(ty)
}

/// Index just past the method chain that continues after the call opening at `open`.
fn chain_end(src: &[u8], open: usize) -> usize {
    let mut at = close_of(src, open);
    loop {
        let mut next = at;
        while next < src.len() && src[next].is_ascii_whitespace() {
            next += 1;
        }
        if next >= src.len() || src[next] != b'.' {
            return at;
        }
        let mut paren = next + 1;
        while paren < src.len() && is_ident(src[paren]) {
            paren += 1;
        }
        if paren >= src.len() || src[paren] != b'(' {
            return at;
        }
        at = close_of(src, paren);
    }
}

/// `(name, returns a kit Button)` of every `fn` in `source`.
fn helper_kinds(source: &str) -> Vec<(String, bool)> {
    source
        .match_indices("fn ")
        .filter(|(at, _)| *at == 0 || !is_ident(source.as_bytes()[at - 1]))
        .filter_map(|(at, _)| {
            let rest = &source[at + 3..];
            let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            let signature = &rest[..rest.find(['{', ';']).unwrap_or(rest.len())];
            let returns = signature.rsplit_once("->").map(|(_, ty)| ty.trim().trim_end_matches("where").trim());
            (!name.is_empty()).then(|| (name, returns.is_some_and(|ty| ty == "Button" || ty.starts_with("Button "))))
        })
        .collect()
}

/// Names of helpers returning a kit Button: those defined in `local`, plus those whose every
/// definition in the tree (`global`) returns one.
fn button_helpers(local: &[(String, bool)], global: &BTreeMap<String, bool>) -> Vec<String> {
    let mut names: Vec<String> = global.iter().filter(|(_, only_button)| **only_button).map(|(name, _)| name.clone()).collect();
    names.extend(local.iter().filter(|(_, button)| *button).map(|(name, _)| name.clone()));
    names.retain(|name| local.iter().all(|(local_name, button)| local_name != name || *button));
    names
}

/// How many custom elements in `source` take a click without being a tab stop; `kit` names
/// the helpers that build kit Buttons.
fn mouse_only_clicks(source: &str, kit: &[String]) -> usize {
    let src = source.as_bytes();
    source
        .match_indices(CLICK)
        .filter(|(at, _)| {
            let (start, mut root, is_var) = chain_root(src, *at);
            if is_var {
                root = resolve_var(source, &root, start, MAX_HOPS).unwrap_or(root);
            }
            let chain = &source[start..chain_end(src, at + CLICK.len() - 1)];
            let is_kit = KIT_ROOTS.contains(&root.as_str()) || kit.contains(&root);
            !is_kit && !STOP_MARKERS.iter().any(|marker| chain.contains(marker))
        })
        .count()
}

fn allowances() -> BTreeMap<String, usize> {
    let text = fs::read_to_string(ALLOWLIST).unwrap_or_default();
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(path, count)| (path.trim().to_string(), count.trim().parse().expect("a count")))
        .collect()
}

#[test]
fn clickable_custom_elements_are_tab_stops() {
    let mut files = Vec::new();
    collect_rust_files(Path::new(UI_ROOT), &mut files);
    files.retain(|file| {
        let path = file.to_string_lossy().replace('\\', "/");
        !path.ends_with("/tests.rs") && !path.contains("/tests/")
    });
    let sources: Vec<(String, String)> = files.iter().map(|file| (file.to_string_lossy().replace('\\', "/"), fs::read_to_string(file).expect("a source file"))).collect();
    let mut global = BTreeMap::new();
    for (name, button) in sources.iter().flat_map(|(_, source)| helper_kinds(source)) {
        *global.entry(name).or_insert(true) &= button;
    }
    let allowed = allowances();
    let mut found = BTreeMap::new();
    for (path, source) in sources {
        let count = mouse_only_clicks(&source, &button_helpers(&helper_kinds(&source), &global));
        if count > 0 || allowed.contains_key(&path) {
            found.insert(path, count);
        }
    }
    let mut report = Vec::new();
    for (path, count) in &found {
        let allowance = allowed.get(path).copied().unwrap_or(0);
        if *count > allowance {
            report.push(format!("{path}: {count} mouse-only on_click (allowed {allowance}); make it a tab stop with `pressable` / `keyboard_stop`"));
        } else if *count < allowance {
            report.push(format!("{path}: {count} mouse-only on_click, down from {allowance}; lower its line in {ALLOWLIST}"));
        }
    }
    if std::env::var("FOCUS_STOPS_PRINT").is_ok() {
        found.iter().filter(|(_, count)| **count > 0).for_each(|(path, count)| println!("{path} {count}"));
    }
    assert!(report.is_empty(), "keyboard reachability:\n{}", report.join("\n"));
}

#[test]
fn chain_roots_are_found() {
    let src = "let a = div().id(\"x\").px(theme.spacing_sm)\n    .on_click(move |_, w, cx| go(w, cx)).child(b);";
    let dot = src.find(CLICK).unwrap();
    assert_eq!(chain_root(src.as_bytes(), dot).1, "div");
    let kit_var = "let button = Button::new(id).ghost();
let button = button.small();
button.on_click(f)";
    assert_eq!(mouse_only_clicks(kit_var, &[]), 0);
    assert_eq!(mouse_only_clicks("tipped_icon_button(id, icon, label, move |button| button.on_click(f))", &[]), 0);
    assert_eq!(mouse_only_clicks("let card = div().id(x);
card.on_click(f)", &[]), 1);
    assert_eq!(mouse_only_clicks(src, &[]), 1);
    assert_eq!(mouse_only_clicks("Button::new(id).ghost().on_click(f)", &[]), 0);
    assert_eq!(mouse_only_clicks("div().id(i).on_click(f).keyboard_stop(theme, g)", &[]), 0);
    assert_eq!(mouse_only_clicks("row.on_click(f)", &[]), 1);
    let helpers = helper_kinds("fn small(id: &str) -> Button {\n}\nfn card() -> Div { div() }");
    assert_eq!(helpers, vec![("small".to_string(), true), ("card".to_string(), false)]);
    assert_eq!(mouse_only_clicks("small(\"a\").on_click(f)", &["small".to_string()]), 0);
}
