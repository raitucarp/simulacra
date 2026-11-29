//! The explorer page's markup: the document head (up to the style) and the body (up to the
//! script): a token field, a mode picker, the query and variables editors, the action buttons
//! and the result pane.

/// From the doctype to the style element.
pub(super) const HEAD: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Simulacra API explorer</title>
"##;

/// The body, before the script.
pub(super) const BODY: &str = r##"<body>
<header>
  <h1>Simulacra API explorer</h1>
  <label class="row">Token <input id="token" type="password" size="40" autocomplete="off" placeholder="from Settings › Advanced"></label>
  <select id="mode"><option value="graphql">GraphQL</option><option value="rpc">JSON-RPC</option><option value="rest">REST GET</option></select>
  <span class="muted">Requests go to this app only (127.0.0.1).</span>
</header>
<main>
  <section>
    <textarea id="query" spellcheck="false"></textarea>
    <textarea id="vars" spellcheck="false" placeholder="GraphQL variables (JSON)"></textarea>
    <div class="row">
      <button id="run">Run</button>
      <button id="sub" class="ghost">Subscribe (GraphQL)</button>
      <button id="schema" class="ghost">Schema</button>
      <button id="shot" class="ghost">Snapshot window</button>
    </div>
  </section>
  <section><pre id="out" class="muted">Results appear here.</pre><div id="img"></div></section>
</main>
"##;
