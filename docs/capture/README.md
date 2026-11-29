# Documentation screenshots

## `docs-capture` (the pipeline to use)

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
```

| Path | What it is |
|---|---|
| `shots/run-*.json` | Runnable shots: entries with `actions`. `set` is `docs` (published, the default) or `check` (only looked at). |
| `public/screenshots/<id>.webp`, `light/<id>.webp` | The dark pictures and their light twins (lossless WebP). |
| `components/screenshots.json` | The manifest the site reads; a run adds to it. |
| `capture/golden/<id>.json` | `ui.dump` of each published picture, compared by `--compare`. |
| `target/docs-capture/` | Contact sheets of the last run and `compare/report.html` (never committed). |

A shot has an `id`, a `subject` (what it must show), a `page`, a `fixture` (`demo`, `busy` or
`empty`), a `window` size and `actions`:

| `do` | Parameters |
|---|---|
| `nav`, `settings`, `command`, `reveal`, `composer`, `palette`, `network`, `close_settings` | `tab`; `tab`; `key`; `post`; `mode`, `post`; `mode`; `id` |
| `click`, `double_click`, `right_click`, `hover`, `scroll`, `drag`, `open_menu` | an element (`target`, `label`, `role`, `text`, `index`) or `x` and `y` |
| `type`, `key` | `text`; `keys` |
| `theme`, `set`, `resize` | `appearance.set`; a preferences `patch`; `width`, `height` |
| `wait` | `ms`, or an element and `state`, or nothing (until the window holds still) |
| `mark` | remembers the window for a `change` |
| `snapshot` | `id`; `of`: `window`, `element`, `region`, `menu` (every open menu) or `change` (since the mark); `padding`; `crop` |

The parameters are the developer API's own. `cargo test --lib docs_capture::` checks every shot: the
actions parse, and every id, tab, command, post and word they name exists. A right click on a text
field opens the operating system's own menu, which cannot be captured and holds the app until it is
closed: leave those out.

## The older scripts

Kept until every old shot is converted or dropped; do not add to them.

Every image in the guide is captured from the real app by replayable scripts, so the whole set can
be re-shot after a UI change. Windows only (it drives the window with SendInput, captures it with
`PrintWindow` and finds labels with the built-in Windows OCR engine).

| Path | What it is |
|---|---|
| `shots/<area>.json` | The shot lists: every screenshot id, the page that uses it, what it must show and how to get there. |
| `scenes/<area>.ps1` | The scripts that perform those steps and save each capture. |
| `run.ps1` | Starts Simulacra on a fresh throw-away profile at a 1440×900 client area and runs the scenes. |
| `scripts/Simulacra.psm1` | Window, keyboard, mouse, capture and OCR helpers the scenes use. |
| `scripts/ocr.ps1` | Windows OCR of one image (runs under Windows PowerShell 5.1). |
| `stub-ai.mjs` | A local stand-in for an OpenAI-compatible engine, so AI features can be shown without keys. |
| `convert.py` | `raw/<theme>/*.png` → `public/screenshots/**/*.webp` and `components/screenshots.json`. |
| `contact_sheet.py` | Tiles captures into sheets for reviewing layout at a glance. |

## Re-shooting everything

```powershell
cargo build                                    # from the repository root
node docs/capture/stub-ai.mjs                  # in a second terminal, for the AI scenes
pwsh docs/capture/run.ps1                      # dark theme (about 20 minutes)
pwsh docs/capture/run.ps1 -Theme light         # optional light-theme twins
python docs/capture/convert.py                 # WebP + manifest (needs Pillow)
node docs/scripts/check-mdx.mjs                # every <Screenshot id> resolves
```

Runs happen in the background, so the computer stays usable: Simulacra waits off-screen below the
primary monitor, clicks, keys and wheel turns are posted to its window (`scripts/SimPost.cs`), and
captures read the window itself. Simulacra takes the foreground once as it starts; the run hands it
straight back. A paste of a sample file borrows the clipboard for a moment and puts it back after.
`-Foreground` drives the real pointer and keyboard on a topmost window instead (needed only for the
vault's drag-from-Explorer overlay); leave the mouse and keyboard alone during such a run.
`pwsh docs/capture/run.ps1 -Scenes vault` re-shoots one area; a failed step is reported at the end
and the run carries on.

AI answers shown in screenshots come from `stub-ai.mjs`, which stitches canned sentences around the
words of each request. They illustrate where answers appear, not what a real model would say.
