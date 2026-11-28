//! The fixed parts of the kit page: styles, the copy-button script and HTML escaping. The page
//! is self-contained (no network); it is generated at run time and never committed.

/// The document start up to `<body>`; `{title}` is replaced.
pub const HEAD: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
:root { --bg: #f6f4ef; --card: #fff; --ink: #1d2230; --muted: #5d6475; --line: #ddd8cc; --accent: #5b4bd6; }
@media (prefers-color-scheme: dark) { :root { --bg: #15171f; --card: #1f2230; --ink: #eceaf4; --muted: #a3a8b8; --line: #343849; --accent: #a99cff; } }
* { box-sizing: border-box; }
body { margin: 0; padding: 24px 16px 64px; background: var(--bg); color: var(--ink); font: 15px/1.5 system-ui, sans-serif; }
main { max-width: 1100px; margin: 0 auto; }
h1 { margin: 0 0 4px; font-size: 24px; }
.intro, .muted, small { color: var(--muted); }
.job { background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: 16px; margin: 16px 0; }
.job h2 { margin: 0 0 12px; font-size: 17px; }
.job h2 .n { color: var(--accent); margin-right: 6px; }
.job h2 .kind { color: var(--muted); font-weight: normal; font-size: 13px; margin-left: 6px; }
.row { display: flex; gap: 16px; flex-wrap: wrap; }
.row > img, .row > .missing { width: 260px; max-width: 100%; height: auto; border-radius: 6px; border: 1px solid var(--line); background: #ff00ff; }
.row > .missing { background: none; padding: 12px; }
.row > div { flex: 1 1 360px; min-width: 0; }
ol.steps { margin: 0 0 10px; padding-left: 20px; }
code { font: 13px ui-monospace, monospace; background: color-mix(in srgb, var(--line) 45%, transparent); padding: 1px 4px; border-radius: 4px; word-break: break-all; }
textarea { width: 100%; height: 120px; font: 13px ui-monospace, monospace; color: var(--ink); background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 8px; }
button { margin-top: 6px; font: inherit; padding: 6px 14px; border-radius: 6px; border: 1px solid var(--accent); background: var(--accent); color: #fff; cursor: pointer; }
details.done { margin-top: 24px; }
details.done li { color: var(--muted); }
</style>
</head>
<body>
<main>
"#;

/// The copy buttons (the clipboard API, else a selection copy) and the document end.
pub const FOOT: &str = r#"</main>
<script>
document.addEventListener('click', (event) => {
  const button = event.target.closest('button[data-copy]');
  if (!button) return;
  const text = document.getElementById(button.dataset.copy);
  const done = () => { button.textContent = 'Copied'; setTimeout(() => { button.textContent = 'Copy prompt'; }, 1500); };
  const fallback = () => { text.select(); document.execCommand('copy'); done(); };
  if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(text.value).then(done, fallback); else fallback();
});
</script>
</body>
</html>
"#;

/// `text` safe inside HTML text and quoted attributes.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
