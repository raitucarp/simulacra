# Documentation screenshots

`docs-capture` runs the shot lists against the app through its developer API, in Rust like the rest
of the repository. The app runs in the background on a throw-away profile with demo data and a
stopped clock, so two runs give the same pictures; the pointer, the keyboard and the windows of the
desktop are never touched.

```text
cargo build --features codegen --bin simulacra --bin docs-capture
cargo run --features codegen --bin docs-capture -- --list
cargo run --features codegen --bin docs-capture -- --theme both            # publish every docs shot
cargo run --features codegen --bin docs-capture -- --only tools-post-menu  # publish one
cargo run --features codegen --bin docs-capture -- --compare               # report what changed, publish nothing
cargo run --features codegen --bin docs-capture -- --set check --out DIR   # the menu check, into DIR
cargo run --features codegen --bin docs-capture -- --shots DIR --out DIR2  # a list of your own, into DIR2
```

| Path | What it is |
|---|---|
| `shots/run-*.json` | The shots: entries with `actions`. `set` is `docs` (published, the default) or `check` (only looked at). |
| `files/` | Sample files for `import` and for typed paths: notes, two EPUBs (one that takes seconds to read), images, a voice note, a PDF, a text over 1 MB, a sealed snapshot (passphrase `lantern orbit pickle granite meadow quiver`). |
| `public/screenshots/<id>.webp`, `light/<id>.webp` | The dark pictures and their light twins (lossless WebP). |
| `components/screenshots.json` | The manifest the site reads; a run adds to it. |
| `capture/golden/<id>.json` | `ui.dump` of each published picture, compared by `--compare`. |
| `target/docs-capture/` | Contact sheets of the last run and `compare/report.html` (never committed). |

## A shot

An `id`, a `subject` (what it must show), a `page`, a `fixture` (`demo`, `busy` or `empty`), a
`window` size, `ai` and `actions`:

| `do` | Parameters |
|---|---|
| `nav`, `settings`, `command`, `reveal`, `composer`, `palette`, `network`, `close_settings` | `tab`; `tab`; `key`; `post`; `mode`, `post`; `mode`; `id` |
| `click`, `double_click`, `right_click`, `hover`, `scroll`, `drag`, `open_menu` | an element (`target`, `label`, `role`, `text`, `index`) or `x` and `y` |
| `type`, `key` | `text`; `keys` |
| `import` | `paths`: files of `files/`, handed to the window as if dropped on it: attached by the open composer, taken by the open voice note or restore sheet, otherwise read by the import sheet |
| `theme`, `set`, `resize` | `appearance.set`; a preferences `patch`; `width`, `height` |
| `wait` | `ms`, or an element and `state`, or nothing (until the window holds still) |
| `mark` | remembers the window for a `change` |
| `snapshot` | `id`; `of`: `window`, `element`, `region`, `menu` (every open menu) or `change` (since the mark); `padding`; `crop` |

The parameters are the developer API's own. In typed text, `{files}` stands for the absolute path of
`files/` (`{files}/picture.png` fills the composer's image path field). `cargo test --lib docs_capture::`
checks every shot: the actions parse, and every id, tab, command, post, word and sample file they
name exists. A right click on a text field opens the operating system's own menu, which cannot be
captured and holds the app until it is closed: leave those out. Text typed into the Forge's own fields (name, handle) does not arrive, because a click does not focus them: pick a name idea chip and `Suggest` instead. A failed shot gets a second try in a
fresh app.

## The stand-in AI

A shot with `"ai": true` runs against a stand-in for an OpenAI-compatible engine that `docs-capture`
serves on `127.0.0.1:8765` (where the demo data points its Custom Endpoint) while the shot runs.
Chat answers are sentences stitched from the request's own words, JSON-schema requests get
schema-shaped JSON, and embeddings are hashed bags of words, so related texts are close. Everything
is deterministic. The pictures show where answers appear, not what a real model would say.

The app is started afresh for the first shot that needs it and again for the first that does not, so
nothing leaks between the two kinds. Keep such shots together in `run-ai.json`; shots that need
semantic search set the embeddings provider to Custom with the same address first (see its entries).
