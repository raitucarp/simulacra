# Writing the Simulacra docs

The site is Next.js + [Fumadocs](https://fumadocs.dev), exported as static HTML to GitHub Pages.
Pages are MDX under `content/docs/`; screenshots are WebP under `public/screenshots/`.

## Sections

| Folder | What goes there | Diátaxis type |
|---|---|---|
| `getting-started/` | Install, first launch, the window, first steps | Tutorial (short) |
| `concepts/` | What things *are* and why they work the way they do | Explanation |
| `tutorials/` | One end-to-end outcome, start to finish, with every click | Tutorial |
| `guides/<area>/` | Every feature, view and control of one area of the app | How-to + description |
| `reference/` | Tables to look things up: shortcuts, commands, settings, formats | Reference |

Each folder has a `meta.json` with `title`, optional `icon` (a [Lucide](https://lucide.dev/icons) name in
PascalCase, e.g. `"BookOpen"`) and `pages` (file names without `.mdx`, in reading order).

## Voice

- Second person, present tense, plain words: "Press <Shortcut keys="Ctrl+N" /> to start a thread."
- Lead with what the reader can do and why it matters, then how. One idea per paragraph.
- Compact: short paragraphs (1–3 sentences), tables for option lists, numbered `<Steps>` for procedures.
- Use the app's exact labels (from `locales/en.yml`) wrapped in `<UiLabel>`: <UiLabel>Import file</UiLabel>.
- Never invent behaviour. Every claim must be traceable to the source (`src/`) or `locales/en.yml`.
  When unsure, leave it out rather than guess.
- No marketing superlatives, no emoji, no "simply"/"just"/"easily".
- Say where things are by region: the **title bar**, the **left sidebar** (expanded or the icon **rail**),
  the **centre column**, the **right sidebar**, a **sheet** (a modal panel), a **popover**, a **menu**.

## Levels and pictures

The header of every page shows a drawing and, outside the reference, a level. Both come from the page's
section (`lib/sections.ts`) unless the page's frontmatter says otherwise:

```yaml
level: beginner # beginner, comfortable or expert
illustration: spot/writing # a key of lib/illustrations.ts
```

| Level | The reader |
|---|---|
| `beginner` | has installed the app this week and knows none of its words |
| `comfortable` | uses it most days and wants to get more out of it |
| `expert` | wants every last control |

Every page has at least one illustration of its own (in the frontmatter or in the text) and at least one
screenshot in both themes.

## Plain words

The guide is for people who have never seen the app. `scripts/jargon.json` lists the words it does without
and what to write instead. When a page cannot do without one, add the word to that page's `allow` entry and
explain it there.

## Page template (guides)

```mdx
---
title: Knowledge Vault
description: One sentence saying what this feature is for (shown under the title and in search).
icon: BookOpen
level: comfortable
illustration: spot/reading
---

One or two sentences of orientation: what it is, when you would use it.

<Screenshot id="vault-overview" alt="The Knowledge Vault with three documents" caption="The vault of the Stoa network." />

## Open it
How to get here: sidebar item, shortcut, palette command.

## Anatomy
A numbered or bulleted walk through every region and control visible in the screenshot.

## <Task 1> / <Task 2>
<Steps>
<Step>
### Do the first thing
Explanation.
</Step>
</Steps>

## Options
| Option | What it does | Default |

## Tips and limits
Edge cases, what happens on errors, what is not possible.

## Related
Links to concepts, tutorials, reference.
```

## Components available in MDX

| Component | Use |
|---|---|
| `<Screenshot id="…" alt="…" caption="…" size="full\|md\|sm" />` | A capture. `id` must be in a shot list. `size` defaults from the image width. Shown in the reader's theme when a light twin exists, centred, never larger than it is. A click or Enter opens it full screen: the arrow keys move between the pictures of the page, Esc closes. |
| `<ScreenshotGrid cols={2}>…</ScreenshotGrid>` | Small captures side by side. |
| `<Shortcut keys="Ctrl+Shift+P" />` | A chord. Write the Windows form; ⌘ for macOS is added automatically. Use `mac={false}` for keys that are the same everywhere. |
| `<Kbd>Esc</Kbd>` | A single key. |
| `<UiLabel>New Persona</UiLabel>` | A label exactly as shown in the app. |
| `<Callout type="info\|warn\|error\|success\|idea" title="…">…</Callout>` | Notes. Use sparingly. |
| `<Steps><Step>…</Step></Steps>` | Numbered procedures (each step starts with a `###` heading). |
| `<Tabs items={['Windows','macOS','Linux']}><Tab value="Windows">…</Tab></Tabs>` | Per-platform text. |
| `<Cards><Card title="…" href="/docs/…" description="…" /></Cards>` | Link grids on index pages. |
| `<Accordions><Accordion title="…">…</Accordion></Accordions>` | FAQs. |
| `<Files><Folder name="…" defaultOpen><File name="…" /></Folder></Files>` | A folder with its files. |
| `<Hero title="…" eyebrow="…" illustration="spot/writing" alt="…" download>…</Hero>` | A wide opening panel for the first page of a section. `download` adds the download buttons. |
| `<Illustration name="spot/writing" alt="…" size="xs\|sm\|md\|lg" caption="…" />` | A drawing from the app's Flat pack, readable in light and dark. `look="plain"` leaves out the glow behind it. |
| `<LevelBadge level="beginner\|comfortable\|expert" />` | Who a part of a page is for. The page's own level goes in its frontmatter. |
| `<Reveal>…</Reveal>` | Content that drifts into place as it scrolls into view. For showpieces, not for ordinary paragraphs. |
| `<FeatureCards cols={3}><FeatureCard title="…" href="/docs/…" illustration="…" level="…" description="…" /></FeatureCards>` | Cards with a picture. Without `href` a card is not a link. |
| `<NextSteps><NextStep href="/docs/…" /></NextSteps>` | Where to go after this page, two to four cards. Picture, level, title and description come from the page itself; `title` and `description` replace them. |
| `<Download />` | The download buttons: the reader's own system first, every other file below. `align="center"` centres them. |
| `<DownloadTable />` | Every file with its size, how to install it and its fingerprint. |
| `<DownloadBand title="…">…</DownloadBand>` | A wide closing panel with the download buttons. |

Tables scroll sideways inside their own frame when they are wider than the screen, with the first column
kept in view: put the name of the thing in the first column.

Links between pages are absolute: `[the vault](/docs/guides/vault)`.

MDX pitfalls: escape `{`, `}`, `<` and `>` in prose (`\{`, `&lt;`), close every tag, and keep a blank
line around components that contain Markdown.

## Illustrations

They are files of the app's built-in Flat pack (`assets/packs/flat/`), copied as they are into
`public/illustrations/` under the same key, and listed with their size in `lib/illustrations.ts`. To use
another one, look at it on a light and on a dark background, copy it, and add its line. Keep to the few
the site needs. Leave `alt` empty only when the words beside the picture already say what it shows.

## Motion and colour

Gradients, glass and glow are the `--sim-…` tokens at the top of `app/global.css`; use those, never a
colour of your own. All motion stands inside `@media (prefers-reduced-motion: no-preference)` and hides
nothing when it does not run.

## Downloads

`lib/downloads.ts` knows every file on offer. The build asks GitHub for the newest release once
(`next.config.mjs`) and links to its files directly; without an answer it uses the release pinned in that
module. Write `<Download />` or `<DownloadTable />` instead of a file name or a version.

## Checks

`npm run check` runs them all. The last three report what is still to do and fail only with `--strict`;
`--list` prints every line.

| Script | Checks |
|---|---|
| `check-mdx.mjs` | every page compiles, has a title, and uses only declared captures |
| `check-links.mjs` | every link between pages leads to a page |
| `check-downloads.mjs` | every download link answers and has the size the site says (skipped when offline) |
| `check-pictures.mjs` | every page has an illustration and a screenshot, in both themes |
| `check-jargon.mjs` | no word of `jargon.json` outside its allow list |
| `check-coverage.mjs` | every command, settings tab and shortcut of the app is on a page |

## Screenshots

Every image comes from a **shot list** in `capture/shots/<area>.json`, an array of:

```json
{
  "id": "vault-import-sheet",
  "page": "guides/vault/import.mdx",
  "kind": "window | region | element",
  "subject": "What the image must show, precisely enough to verify it.",
  "region": "For region/element shots: what to crop to (e.g. 'the import sheet only').",
  "setup": "State to prepare first (data to create, settings to change), or empty.",
  "steps": ["Press Ctrl+2", "Click Import file", "…"]
}
```

- `window`: the whole app window. `region`: one panel, sheet or column. `element`: a single control,
  card, chip or menu (the most granular, atomic level).
- Ids are kebab-case, prefixed by area (`vault-`, `forge-`, `review-`…), unique across all lists.
- Steps use exact labels and shortcuts so a person (or a script) can reproduce the image.
- Captures are taken from the seeded first-run data of a fresh profile unless `setup` says otherwise.

`npm run shots` (see `capture/README.md`) converts raw captures into `public/screenshots/` and
regenerates `components/screenshots.json`. A light twin of a capture is `public/screenshots/light/<id>.webp`, marked
`"light": true` in that list. The build makes smaller copies of wide captures for phones by itself.
