//! The explorer page's style sheet: light and dark from the system, a two-column layout that
//! stacks on narrow windows.

pub(super) const CSS: &str = r##"
  :root { color-scheme: light dark; --bg: #f7f7f8; --fg: #1d1d21; --muted: #6b6b76; --panel: #fff; --line: #d9d9de; --accent: #5b5bd6; }
  @media (prefers-color-scheme: dark) { :root { --bg: #141417; --fg: #ececf1; --muted: #9a9aa6; --panel: #1d1d22; --line: #33333b; --accent: #8b8bff; } }
  * { box-sizing: border-box; }
  body { margin: 0; font: 14px/1.45 system-ui, sans-serif; background: var(--bg); color: var(--fg); }
  header { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; padding: 12px 16px; border-bottom: 1px solid var(--line); }
  header h1 { font-size: 16px; margin: 0 12px 0 0; }
  main { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; padding: 12px 16px; }
  @media (max-width: 860px) { main { grid-template-columns: 1fr; } }
  section { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px; display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  textarea, input, select, button { font: 13px ui-monospace, monospace; color: var(--fg); background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 6px 8px; }
  textarea { width: 100%; min-height: 220px; resize: vertical; }
  #vars { min-height: 80px; }
  button { cursor: pointer; background: var(--accent); color: #fff; border: none; }
  button.ghost { background: transparent; color: var(--fg); border: 1px solid var(--line); }
  pre { margin: 0; white-space: pre-wrap; word-break: break-word; max-height: 70vh; overflow: auto; font: 12px ui-monospace, monospace; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  .muted { color: var(--muted); }
  img { max-width: 100%; border: 1px solid var(--line); border-radius: 6px; }
"##;
