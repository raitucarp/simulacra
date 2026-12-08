# Simulacra Illustration Style Guide (Flat Vector)

Every illustration is an SVG **template**. At load time the app replaces `{{token}}` placeholders
with colors from the active theme palette, so each illustration matches all 28 themes.

## Placeholders (palette keys, see `assets/themes/*.json`)
`{{bg}} {{surface}} {{elevated}} {{border}} {{fg}} {{fg_muted}} {{accent}} {{accent_2}}
{{agent}} {{success}} {{warning}} {{danger}} {{info}} {{selection}}`

Portrait parts add two non-theme placeholders, filled from the agent's chosen look:
- `{{skin}}`: skin fill (face, ears, neck) in `portrait/face/*`.
- `{{hair}}`: hair and eyebrow fill in `portrait/hair/*` and `portrait/brows/*`.

Form parts (`forms/**`) use two others instead, filled from the form's swatches (never `{{skin}}`/`{{hair}}`):
- `{{primary}}`: the body's main fill (the can, the crown of the tree, the water drop).
- `{{secondary}}`: its second fill (label, trunk, inner flame, face panel).

Never hardcode a hex color. The only literal colors allowed: `none`, `#000` / `#fff` used *only* together
with an opacity attribute (`fill-opacity`, `stroke-opacity`, `stop-opacity`): shading layers (e.g. a 12%
black shadow) and, in portrait parts only, facial "ink" (pupils, lips, mouth interior), eye whites, teeth,
and garments that must stay white/black on every theme (lab coat, scholar gown).

## Canvas sizes
| Kind | viewBox | Path |
|---|---|---|
| Trait option card | `0 0 160 120` | `illustrations/<group>/<key>.svg` |
| Step banner | `0 0 320 120` | `illustrations/steps/<step>.svg` |
| Class art | `0 0 200 240` | `illustrations/classes/<class>.svg` |
| Full palette art | `0 0 200 240` | `illustrations/palettes/<palette>.svg` |
| Step palette card, category icon | `0 0 160 120` | `illustrations/palette_steps/<palette>.svg`, `illustrations/palette_categories/<category>.svg` |
| Guide pose | `0 0 128 128` | `illustrations/guide/<pose>.svg` |
| Empty state | `0 0 240 160` | `illustrations/empty/<name>.svg` |
| Visual guide scene (guide cards, the tour, coach marks) | `0 0 160 120` | `illustrations/guides/<scene>.svg` |
| Frame tool card, hat, Cynefin domain, quadrant, empty slot | `0 0 160 120` | `illustrations/frames/<key>.svg` |
| Post symbol (entry state, note, signifier) | `0 0 64 64` | `illustrations/symbols/<key>.svg` |
| Garden stage (seed, budding, evergreen) | `0 0 64 64` | `illustrations/garden/<maturity>.svg` |
| Journey badge, trophy, class emblem, tree, flower, roof | `0 0 128 128` | `illustrations/journey/<family>/<key>.svg` |
| Journey quest scene | `0 0 320 120` | `illustrations/journey/scenes/<scene>.svg` |
| Journey Pomodoro scene | `0 0 240 160` | `illustrations/journey/pomodoro/<stage>.svg` |
| Splash brand mark | `0 0 160 120` (hand-drawn, like the guide owl) | `illustrations/splash/brand.svg` |
| Portrait part | `0 0 256 256` (layered, shared origin) | `illustrations/portrait/<layer>/<variant>.svg` |
| Form part | `0 0 256 256` (layered, shared origin) | `illustrations/forms/<kind or shared>/<layer>/<variant>.svg` |

## Portrait layers
Stack order (bottom to top): `back, face, outfit, mouth, eyes, brows, hair, accessory`.
Shared anchors: head centre `(128,112)`, eyes at `y=116` (`x=108` / `x=148`), brows `y~98`, mouth `y~148`,
shoulders from `y~188`. Every face shape covers `x 92-164, y 90-160`, so features align on all of them.
`accessory/none.svg` is intentionally empty; `back/*` fill the whole canvas.

## Forms (non-human bodies)
Kinds: `creature plant object element machine place abstraction`, eight forms each (the `body` layer). Each
kind's `forms/<kind>/catalog.json` lists, in paint order (`stack`), every layer's `variants` (the first is
the default), the `primary`/`secondary` swatches (`{key, hex}`) and per-form hints (`anchor`, `prefer`).
- **Stack:** `back, aura, body, finish, markings, mouth, eyes, accessory`. `back`, `eyes` and `mouth` come
  from `forms/shared/` (`"dir": "shared"`), so one face set fits every non-human body.
- **`none`** is a reserved variant with no file: it draws nothing (eyes/mouth `none` for pure objects).
- **Face anchors:** face centre `(128,136)`, eyes at `y=124` (`x=110` / `x=146`), mouth at `y=152`. A body
  keeps `x 92-164, y 106-166` solid, or its catalog hint `anchor: [dx, dy, scale]` moves the eyes, mouth
  and accessory (`"anchor": true` layers) onto its own face area. Accessories are drawn on the default face.
- **Silhouette:** every body defines `<clipPath id="form-silhouette">` (`<use>` of its outline shapes,
  ids `fs0, fs1, …`; the one id exception, since a composition holds a single body). `finish` and
  `markings` (`"clip": true`) are canvas-wide textures the composer clips to it.
- **Aura** paints behind the body over the whole canvas; **finish** is a translucent overlay (gloss, rust,
  frost), **markings** a pattern (stripes, spots, windows). A tiled `<pattern id="g-…">` is fine.
- Organic "ink" on bodies (a nose, pupils) is `#000`/`#fff` with an opacity, never `{{fg}}` (light on dark
  themes).

## Symbols
Core bullet-journal symbols shown in place of a post's avatar (`symbols/<entry>_<state>.svg`, `note.svg` and
one per signifier). Each is a backdrop disc in `{{elevated}}` ringed by its hue at `stroke-opacity="0.5"`, with
one bold glyph: a task's dot, cross or chevrons, an event's ring (a filled disc with an `{{elevated}}` hole),
the note's dash. Glyphs are solid bars (stroke 4-6), so they read at avatar size; no shadow ellipse. Each
state keeps its own shape, never just a colour.

## Garden stages
One per stage of a garden note (`garden/seed.svg`, `garden/budding.svg`, `garden/evergreen.svg`), drawn like the
symbols: a backdrop disc in `{{elevated}}` ringed by its hue at `stroke-opacity="0.5"`, with one bold plant: a seed with a
first shoot, a stem with two leaves and a bud, a small conifer. Each stage keeps its own shape, never just a colour.

## Journey
- **Badges** (`journey/badges/<family>_<tier>.svg`): a ribboned medal whose frame tells the tier by its shape as well
  as its colour: bronze a circle, silver a hexagon, gold a starburst, platinum a diamond. The family's emblem sits in a
  disc in `{{elevated}}`, in `{{accent}}` with `{{fg}}` details.
- **Trophies** (`journey/trophies/`): one object on the shared plinth. **Emblems** (`journey/emblems/`): a shield with
  the class's tool. **Scenes** (`journey/scenes/`): a whole `{{elevated}}` card, landscape first.
- **Trees** (`journey/trees/<season>_<stage>.svg`): five growth stages (a seed, a sprout, a sapling, a young tree, a full
  crown) in four seasons: `{{success}}` in spring (with blossom) and summer, `{{warning}}` in autumn, bare with snow
  (`#fff`) in winter. The ground line is at `y=114`, so trees of every stage stand together.
- **Flowers** (`journey/flowers/`): `soil`, then three species at four levels. **Roofs** (`journey/skyline/roof_<level>.svg`)
  sit on a wall drawn by the app: the eaves are at `y=118`.

## Visual rules
- **Shapes:** soft geometric primitives (circles, rounded rects, arcs). `stroke-linecap="round"`, `stroke-linejoin="round"`.
- **Tones:** at most 3 hues per piece + `{{fg}}` for outlines/details. One `linearGradient` per piece max,
  going from a hue to the same hue at lower opacity (never between two hues).
- **Backdrop:** every option card has a rounded backdrop blob in `{{elevated}}` and one accent hue.
- **Depth:** one soft shadow ellipse (`{{fg}}` at `fill-opacity="0.08"`) under the subject.
- **Stroke widths:** 2 (details), 3 (outlines). No hairlines below 1.5 at 160px. Wider strokes (4-9) only
  draw solid shapes (a chain link, a headband, a symbol bar), never outlines.
- **No text** inside illustrations (labels are localized UI). No emoji.
- **IDs:** prefix gradient/clip ids with the file key (`id="g-mbti-intj"`) to avoid collisions.
- **Size:** keep each file under 3 KB (class art, palette art and step banners may use up to 6 KB); no embedded raster
  images, no external refs, no `<style>` blocks. `tests/illustrations.rs` enforces sizes, palette-only
  colors, parseability, and a card for every trait variant.

## Editing
The SVGs and the form catalogs (`forms/<kind>/catalog.json`) are edited directly. Keep palette placeholders
(`{{skin}}`, `{{hair}}`, `{{primary}}`, `{{secondary}}` and the theme color keys) instead of fixed colors, and
run `cargo test --test illustrations --test form_assets` after a change: they check every rule above, that
each option has its card and that every catalog variant has its file.
