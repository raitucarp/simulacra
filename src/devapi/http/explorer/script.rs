//! The explorer page's script: the token from the address fragment (kept for the tab only),
//! sample requests per mode, running GraphQL / JSON-RPC / REST requests, the schema, a window
//! snapshot shown inline, and a GraphQL event subscription over `graphql-transport-ws`.

pub(super) const JS: &str = r##"
const $ = (id) => document.getElementById(id);
const samples = {
  graphql: "query {\n  appInfo { name version os }\n  windowsList { id title viewport { width height } scaleFactor }\n  navCurrent { tab settingsOpen }\n}",
  rpc: JSON.stringify([{ jsonrpc: "2.0", id: 1, method: "app.version" }, { jsonrpc: "2.0", id: 2, method: "ui.find", params: { role: "button", visibleOnly: true } }], null, 2),
  rest: "/api/v1/windows/main/route",
};
const hash = new URLSearchParams(location.hash.slice(1));
if (hash.get("token")) { sessionStorage.setItem("simulacra-token", hash.get("token")); history.replaceState(null, "", location.pathname); }
$("token").value = sessionStorage.getItem("simulacra-token") || "";
$("token").onchange = () => sessionStorage.setItem("simulacra-token", $("token").value);
const setMode = () => { $("query").value = samples[$("mode").value]; };
$("mode").onchange = setMode; setMode();
const headers = () => ({ "Authorization": "Bearer " + $("token").value, "Content-Type": "application/json" });
const show = (value) => { $("out").classList.remove("muted"); $("out").textContent = typeof value === "string" ? value : JSON.stringify(value, null, 2); };
async function run() {
  const mode = $("mode").value, text = $("query").value;
  try {
    let response;
    if (mode === "graphql") {
      const variables = $("vars").value.trim() ? JSON.parse($("vars").value) : undefined;
      response = await fetch("/graphql", { method: "POST", headers: headers(), body: JSON.stringify({ query: text, variables }) });
    } else if (mode === "rpc") {
      response = await fetch("/rpc", { method: "POST", headers: headers(), body: text });
    } else {
      response = await fetch(text.trim(), { headers: headers() });
    }
    const body = await response.text();
    try { show(JSON.parse(body)); } catch { show(body || response.status + " " + response.statusText); }
  } catch (err) { show(String(err)); }
}
$("run").onclick = run;
$("schema").onclick = async () => show(await (await fetch("/graphql/schema.graphql", { headers: headers() })).text());
$("shot").onclick = async () => {
  const response = await fetch("/api/v1/windows/main/snapshots", { method: "POST", headers: headers(), body: "{}" });
  const meta = await response.json(); show(meta);
  if (!meta.url) return;
  const png = await fetch(meta.url, { headers: { ...headers(), Accept: "image/png" } });
  const img = document.createElement("img"); img.src = URL.createObjectURL(await png.blob());
  $("img").replaceChildren(img);
};
$("sub").onclick = () => {
  const socket = new WebSocket("ws://" + location.host + "/graphql/ws", "graphql-transport-ws");
  const lines = [];
  socket.onopen = () => socket.send(JSON.stringify({ type: "connection_init", payload: { token: $("token").value } }));
  socket.onmessage = (message) => {
    const data = JSON.parse(message.data);
    if (data.type === "connection_ack") socket.send(JSON.stringify({ id: "1", type: "subscribe", payload: { query: "subscription { eventsSubscribe { seq kind at data } }" } }));
    lines.push(data); show(lines.slice(-50));
  };
  socket.onclose = (event) => { lines.push({ closed: event.code, reason: event.reason }); show(lines.slice(-50)); };
};
"##;
