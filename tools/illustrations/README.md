# Illustration packs: the generation pipeline

Simulacra draws every illustration from a **pack**. **Classic** (the palette-tinted SVG templates in
`assets/illustrations/`) is always built in and is the fallback for any key a pack does not cover
or that failed QA. **Flat** is a built-in raster pack (`assets/packs/flat/`, the default); **3D
clay**, **Cozy** and **Isometric** are downloadable `.simpack` files. All raster packs are made
with the tools below from images generated in Google Flow, one pack at a time.

The tools are Rust binaries behind the `codegen` feature (their shared code is
`src/illustration_tools/`); nothing else is needed. They find this folder and the repository from
where they were built, so they work from any directory. `cargo run --features codegen --bin <tool>
-- <args>` runs one; for a long session build them once (`cargo build --release --features
codegen`) and run them from `target/release/`.

This folder holds only data: `styles/<pack>.md` (the style guides, each with a
```` ```prompt ```` and a ```` ```sheet-prompt ```` block), `subjects.json` (hand-written subjects and
group sentences), `packs.json` (name, version, description, style and samples of each pack) and
`anchors/<pack>-N.jpg` (the chosen style anchors). Everything the tools write here (`catalog.json`,
`refs/`, `refs-magenta/`, `sheets/`, `inbox/`, `out/`) is git-ignored.

## Keys and files

- A **key** is the Classic asset path without `illustrations/` and `.svg`: `empty/no_posts`,
  `guide/cheer`, `portrait/face/round`, `forms/object/body/tin_can`.
- New art that has no Classic template yet may only use the prefixes **`journey/`** and
  **`guides/`**. A Rust guard test checks that every key of every `assets/packs/*/pack.json` is a
  Classic key or starts with one of these.
- A pack folder holds `pack.json` and one `<key>.webp` per covered key: lossy WebP with alpha
  (libwebp, quality 85, method 6, alpha kept losslessly):

  ```json
  {"id": "flat", "name": "Flat", "version": "1.0.0", "description": "...", "style": "flat",
   "samples": ["guide/cheer", "spot/ideas", "empty/no_posts"],
   "coverage": {"empty/no_posts": {"file": "empty/no_posts.webp", "sha256": "<hex>", "width": 480, "height": 320}}}
  ```

- **Stored size:** twice the canvas width, at most 1024 px (`160x120` -> `320x240`); layers
  `512x512`.
- A **`.simpack`** is a zip with `pack.json` at its root and every coverage file at its `file`
  path. The app refuses an archive whose files do not match their sha256 in `pack.json`.

## Families and fit

| Kind | Fit | Batch |
|---|---|---|
| Splash, palace rooms | splash: trim; palace: **canvas** (whole scene, landmarks fixed) | single |
| Canvases up to 160x120 and 64x64 (trait cards, spot, notice, settings, import, symbols, garden, palette cards, body cards) | trim | 3x3 sheet |
| Guide 128x128, empty states, classes, palettes, step banners | trim | 2x2 sheet |
| Layers `portrait/**`, `forms/**` (256x256) | **canvas** | 3x3 sheet |
| A group of one (vault) or the last lone cell of a group | as above | single |

- **trim**: the keyed subject is cropped to its alpha and padded, centred, to the canvas aspect
  (it fills 80 % of the limiting side).
- **canvas**: the whole image is scaled to the canvas (centre-cropped if its aspect is a little
  off); nothing moves. Palace rooms keep the five landmark positions of
  `src/domain/learning/palace/rooms.rs` (the contact sheet marks them); layers keep the exact
  position of their reference layer.
- **Layered families** (portraits and forms) are stacked at runtime, so each layer must line up
  with its Classic layer: processing compares its alpha with the reference render (alpha IoU at
  least 0.80 for back, face, hair, outfit, body; box IoU at least 0.60 for eyes, mouth, brows,
  accessory, finish, markings and aura). The model often draws a layer in place but at another
  size, so a layer that fails is first scaled uniformly about its own box onto the reference box
  (at most 4x either way) and checked again. Finish and markings are clipped to the body and
  drawn over it, so they must stay see-through: one that is solid (alpha above 230) over more
  than a quarter of the canvas beyond its Classic overlay, or that still does not line up, is
  replaced by the reference render (the Classic overlay). Any other failing layer is left out of
  `pack.json`, and the app then draws the whole avatar in Classic. Layers are generated in **key colours** that the app recolours with the
  persona's choices: neutral grey **`#808080`** for skin (`portrait/face`), hair
  (`portrait/hair`, `portrait/brows`) and a form body's main colour, pure cyan **`#00FFFF`** for a
  form's second colour (`forms/*/body`, `forms/*/markings`). Whites and blacks stay as they are.
- `portrait/accessory/none` is intentionally empty (`generate: false`).

## Workflow

1. **Reference renders** (Classic SVGs filled with the default dark palette, layers in the key
   colours, at 2x canvas):

   ```
   cargo run --features codegen --bin illustration-refs -- tools/illustrations/refs
   cargo run --features codegen --bin illustration-refs -- tools/illustrations/refs-magenta --matte ff00ff
   ```

   `refs/` (transparent) feeds the sheets and the layer alignment check; `refs-magenta/` holds the
   single references to upload to Flow.

2. **Catalog.** `catalog.json` (about 5 MB) lists every key with its canvas, aspect, stored size,
   fit, batch, sheet id, subject, constraints and the full prompt of each pack, in generation
   order (the most visible groups first). Rebuild it after editing `subjects.json`,
   `styles/<pack>.md` or the SVGs:

   ```
   cargo run --features codegen --bin illustration-catalog
   ```

   It prints the entries per group and the batches; a pack whose style guide lacks a block gets
   a placeholder template (reported). Options: `--assets DIR`, `--subjects FILE`, `--styles DIR`,
   `--locale FILE`, `--out FILE`.

3. **Style session.** Before a pack starts, try its look in Flow with the style guide
   (`styles/<pack>.md`) and keep the chosen anchor images as `anchors/<pack>-1.jpg`, `-2.jpg`,
   `-3.jpg` (tracked in git); every later generation of that pack starts from them.

4. **Sheets.** Compose the reference sheets and their prompts:

   ```
   cargo run --features codegen --bin illustration-sheets -- flat                       # every sheet
   cargo run --features codegen --bin illustration-sheets -- flat --group mbti          # one group
   cargo run --features codegen --bin illustration-sheets -- flat --batch trait-mbti-01 # one sheet
   ```

   Each sheet gives `sheets/<pack>/<id>.png` (the references on solid `#FF00FF`, magenta
   gutters, longest side 2048), `<id>.txt` (the prompt, row by row and cell by cell) and
   `<id>.json` (grid, the Flow **aspect** to pick, each cell's key, box and slot). Sheet aspects
   are only ever Flow's five: 16:9, 4:3, 1:1, 3:4 and 9:16 (the Gemini API accepts all five).
   `--placeholder` draws grey boxes for missing reference renders instead of stopping.

   Denser sheets cost less per key. `--grid N` allows up to N rows and columns (catalog sheets
   are 2×2 or 3×3) and `--size 4096` makes the long side 4096. An ad-hoc sheet of any keys that
   share a canvas (and fit) is composed with `--compose`; it has the same json, so
   `illustration-process --sheet <id>` slices it like any other:

   ```
   cargo run --features codegen --bin illustration-sheets -- flat --compose pilot-g4-01 --grid 4 --keys mbti/infj,enneagram/type5w6,...
   ```

   For a full API run, plan every key still to make (`generate: true`, no inbox image of its
   own or of a sheet that holds it, ignoring `_` folders such as `_rejected/`, and not yet in
   the pack's `pack.json`) densely:

   ```
   cargo run --features codegen --bin illustration-sheets -- flat --plan dense --dry-run   # counts and cost only
   cargo run --features codegen --bin illustration-sheets -- flat --plan dense             # sheets + plan-dense.json
   ```

   Keys that share a canvas, fit and layering (the `--compose` rule) go together in catalog
   order, across groups (each cell keeps its own subject): 5×5 for non-layered canvases of
   160×120 or smaller (a 2K cell is about 380 px wide; the pilots of every style sliced all 25
   cards cleanly), 3×3 for the others and for layers (they keep their 512 px); catalog singles stay singles, and a
   lone key left at the end of its run becomes one. Sheets are named `<group>-d<N>-<NN>` after
   their first key's group. The plan, `sheets/<pack>/plan-dense.json`, lists the jobs in
   generation order for `illustration-gemini <pack> --plan dense`.

5. **Generate through the Gemini API** (paid; the key is read only from `GEMINI_API_KEY` and
   never printed, logged or stored):

   ```
   cargo run --locked --features codegen --bin illustration-gemini -- flat pilot-g4-01 pilot-g4-02 --size 2K --dry-run
   cargo run --locked --features codegen --bin illustration-gemini -- flat pilot-g4-01 pilot-g4-02 --size 2K
   cargo run --locked --features codegen --bin illustration-gemini -- flat --plan dense [--group mbti] [--limit 10] --size 2K
   ```

   Each argument is a sheet id (`sheets/<pack>/<id>.json` exists) or a single key; `--plan
   dense` takes the jobs of `plan-dense.json` in order instead (`--group` keeps the jobs whose
   first key is in that group, `--limit` the first N still to do). Each job is
   one `generateContent` request with the anchor `anchors/<pack>-1.jpg`, the reference
   (`sheets/<pack>/<id>.png` or `refs-magenta/<key>.png`) and the prompt (the sheet `.txt`, or
   the catalog's `prompts.<pack>`), asking for one image at the job's aspect and `--size` (1K, 2K
   or 4K; `--model`, default `gemini-nano-banana-2.1`). Before anything is sent it lists the jobs
   with their estimated cost (per image $0.0336 at 1K, $0.0504 at 2K, $0.113 at 4K, plus input
   at $1.50 per million tokens, about 1,120 per input image plus the prompt) and asks
   `Proceed? [y/N]` (`--yes` skips the question; `--dry-run` prints the plan and the request
   with the image data elided and sends nothing). Jobs already in the inbox are skipped. The
   first image of each reply is saved as `inbox/<pack>/<id>.<ext>`; a reply without one prints
   its finish or block reason. Every request's `usageMetadata` and cost go to
   `inbox/<pack>/_api/ledger.jsonl`, with the running total printed. Then run
   `illustration-process` (step 7).

   **Batch mode, at half price.** Add `--batch` and every job goes as one line of a JSONL file
   (its id as `key`, the same request) that is uploaded through the Files API and run as one
   batch, which Google finishes within 24 hours (usually much sooner). The batch is kept in
   `inbox/<pack>/_api/batch.json`; a pack has one at a time. Collect it with

   ```
   cargo run --locked --features codegen --bin illustration-gemini -- clay3d --plan dense --size 2K --batch
   cargo run --locked --features codegen --bin illustration-gemini -- clay3d --collect [--wait]
   ```

   `--collect` prints where the batch stands (`--wait` looks again every two minutes until it
   is done). Once it has succeeded, the responses file is kept as
   `_api/batches-<id>-results.jsonl`, each image is saved as above, its cost goes to the ledger
   at half price (`"batch": true`), and `batch.json` is set aside as `_api/batches-<id>.json`.
   A batch that failed or expired keeps `batch.json`; delete it to submit again.

6. **Or generate in Flow** by hand, with the kit:

   ```
   cargo run --features codegen --bin illustration-kit -- page flat   # writes tools/illustrations/kit/flat.html
   ```

   The page (generated, git-ignored; open it in a browser) lists every generation of the pack in
   catalog order, the most visible groups first: one per sheet id and one per single key with
   `generate: true`. Jobs already in the inbox are collapsed at the end. Each open job shows
   its reference image, the two ingredients to search in Flow's "Add ingredients" picker, in this
   order (`anchor-<pack>.jpg`, then `ref-flat-<id>.png`: the references and all four anchors are
   uploaded to the Flow project once, and every pack reuses the `ref-flat-` names; a missing one
   can be uploaded from the local file the page lists), the Flow aspect, **x2 outputs**, the
   prompt with a copy button and the file name to save as. Use a Nano Banana model whose run
   costs **0 credits**, pick the better of the two images and **Download → 2K Upscaled** (Flow
   serves JPEG). The first `page` also starts the pack's ledger, `kit/<pack>.filed.json`.

   Leave the downloads in your Downloads folder, in page order, and file them:

   ```
   cargo run --features codegen --bin illustration-kit -- file flat                     # all new downloads
   cargo run --features codegen --bin illustration-kit -- file flat --as spot-01        # the newest one, as one job
   cargo run --features codegen --bin illustration-kit -- file flat --from D:\other     # another folder
   ```

   `file` takes the JPEG, PNG and WebP files downloaded since the last filing (oldest first) and
   moves them into the inbox as the open jobs in page order, after checking each against its
   job's Flow aspect (within 3 %). It stops at the first file that does not fit and says what it
   filed and what is left; skip a job or fix the order with `--as ID`. It moves files and never
   deletes any; a job already in the inbox is never overwritten. By hand works too:

   ```
   tools/illustrations/inbox/<pack>/<key>.jpg        # a single, e.g. inbox/flat/empty/no_posts.jpg
   tools/illustrations/inbox/<pack>/<sheet-id>.jpg   # a sheet, e.g. inbox/flat/trait-mbti-01.jpg
   ```

   `.jpg`, `.jpeg`, `.png` and `.webp` are all accepted, and folders whose name starts with `_`
   (for example `inbox/_raw/`) are ignored by the processing. Then run `illustration-process`
   (step 7).

7. **Process.** Keys the magenta out, fits, resizes and writes WebP plus `pack.json` (flat goes
   straight to `assets/packs/flat/`, other packs to `tools/illustrations/out/packs/<pack>/`).
   Keying: magentaness `m = min(R, B) - G` relative to the backdrop colour estimated from the
   image border (so a drifted magenta keys the same), a soft alpha ramp from 0.35 (opaque) to
   0.75 (transparent), interior pixels forced opaque; colours unmixed from the backdrop; edge
   pixels tinted by the backdrop (anti-aliasing and JPEG 4:2:0 chroma fringes, up to 2 px into
   the opaque edge) take the subject's own colour from just inside; any leftover cast is clamped
   (`min(R, B)` at most 6 above `G`); a 1 px feather. Masks, blurs and resizes follow Pillow's
   integer arithmetic, like the original tooling.

   ```
   cargo run --features codegen --bin illustration-process -- flat --key empty/no_posts
   cargo run --features codegen --bin illustration-process -- flat --sheet trait-mbti-01
   cargo run --features codegen --bin illustration-process -- flat --all   # everything in inbox/flat/
   ```

   A sheet is sliced by its json, its boxes scaled to whatever size came back (1024, 2048 or any
   other, as long as the aspect matches). The model keeps the rows and columns but not the exact
   spacing, so each boundary between rows (and between cells of a row) moves to the nearest empty
   magenta band of the generated image; a short last row is split at its widest gaps (it may be
   centred). Layers and palace rooms (fit `canvas`) are cut at their reference box instead. A
   cell with no subject, or with a kept part (at least 0.15 % of its alpha) touching the edge of
   its region, is reported as `REGENERATE <key> [row r, cell c]: <reason>` and left to Classic
   (regenerate that cell alone as a single); a subject may be several separate parts, so parts are
   not counted, and specks below 0.15 % are removed. The run ends with
   `<pack>: N written, M not, K in pack.json (<dir>)`. Runs are idempotent and resumable
   (`out/state/<pack>.json`): unchanged inputs are skipped; `--force` reprocesses them. Other
   options: `--inbox`, `--out-root`, `--work`, `--refs`, `--sheets`, `--catalog`, `--assets`,
   `--name`, `--pack-version`, `--description`, `--sample KEY` (repeatable).

8. **Check.** Automated QA of the whole pack and one contact sheet per group:

   ```
   cargo run --features codegen --bin illustration-process -- flat --check
   ```

   It checks each file's sha256 and stored size, the aspect (within 2 %), transparent corners and
   alpha coverage (0.08-0.92) for trimmed art, and leftover magenta (at most 0.2 % of opaque
   pixels), lists the layers that failed alignment, writes `out/qa/<pack>.json` and
   `out/contact-<pack>-<group>.png` (each image on a checkerboard, a light and a dark backdrop;
   failures framed red; palace landmarks marked) and exits 1 on any failure. Review the contact
   sheets and regenerate rejects.

9. **Downloadable packs.** Build the archive and note its checksum:

   ```
   cargo run --features codegen --bin illustration-simpack -- cozy [--src DIR] [--out DIR]
   ```

   It verifies every file, writes `tools/illustrations/out/cozy-1.0.0.simpack` with the app's own
   archive writer and prints the entry for `assets/packs/downloadable.json` (`id`, `name`,
   `description`, `version`, `url`, `sha256`, `bytes`). The list ships empty; add the entry, with
   the release asset URL, only once the archive is published.

## Tests

```
cargo test --features codegen --lib illustration_tools
```

They use synthetic images only (keying, including a 4:2:0 JPEG of cream and coral shapes that
must key without a pink fringe; fitting; sheets, including a 2048 sheet returned as a 1024 JPEG,
a grid spread over the canvas and a centred short row; empty and edge-touching cells; layer
alignment; QA; the catalog, also of the real tree; archives; and the kit: aspect matching, the
page, job order, filing and its ledger).
The app's own tests use the fixture pack `tests/fixtures/packs/sample/` (and `sample.simpack`).
