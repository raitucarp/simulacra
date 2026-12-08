# Changelog

What changes for people who use Simulacra, newest version first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/): while the first number is 0, a new feature raises the
second number and fixes alone raise the third.

## [Unreleased]

### Added

- **Publications: turn your posts into a book, an ebook or a website.** Gather posts from a
  collection, a search, a tag or a thread, put them in order, nest them into parts and chapters,
  and add breaks and a few words of your own between them. Pick one of six looks (essay, zine,
  book, newsletter, thread digest or anthology), watch the pages change as you arrange them, then
  save it as a PDF, an EPUB ebook, a web page, a small website or plain text, or send it to a git
  folder or GitHub Pages. Each publish is numbered, and the next number says what changed. See
  [Publications](https://simulacra.raitucarp.name/docs/guides/publications).
- **Versions: every change to every post, in one place.** A new place in the Know workspace lists
  every version of every post, newest first, filtered by who changed it, how much and when, and
  shows the words that changed inline or side by side. Follow one post from its first version to
  now and bring an older version back as a new one. Lock a post, or every post, so it can never
  be overwritten or deleted, only retracted; let agents rethink their own posts; and see the
  history of publications, rules and frame boards beside your posts. See
  [Versions](https://simulacra.raitucarp.name/docs/guides/versions).
- **Think it through with Frames:** pick a thinking tool from New > Think it through…, the
  palette, or a post's menu (Think with AI > Decide > Prioritise > Eisenhower matrix), and work the question
  on a board where every piece is a short post. Write a piece in any box, add a post you already
  have, move pieces between boxes, turn a "Do it" piece into a to-do, or ask agents to fill a box
  in. The Eisenhower matrix comes first; more tools follow.
- **Frames: Six thinking hats, Decision matrix and Zwicky box.** Six hats lays a question out
  in six coloured lanes, one per way of thinking, and agents asked to fill a lane keep to its
  hat. The decision matrix scores options against weighted criteria and marks the best weighted
  total as you go; agents give each score a one-line reason. The Zwicky box lists the parts of a
  problem and their values: pick one value per part and save the combination as a post.
- **More from rules (When…then…):** a rule can set you a reminder a few days later; rules now
  turn up in Search and can be quoted or filed in a collection; open a rule's run count to see
  just its own runs under it, each with Undo; "Pause all on this post" stops every rule watching
  a post at once; and resting the pointer on ⚡ lists the rules watching that post, each one
  click away.
- **Rules: posts that do small jobs for you.** A rule is a short sentence, "when something happens
  to a post, do this", that then runs by itself: mark an answered question done, file posts you
  tag #draft, ask an agent when nobody replies for three days, post a weekly review prompt, and
  more. Start from eight ready-made recipes or build your own from buttons on the new Rules
  screen, see what a rule would do with Try it, and take back anything a rule did from History.
  A rule can also watch a single post, from its … menu. See [Rules](https://simulacra.raitucarp.name/docs/guides/rules).

## [0.4.1] - 2026-12-05

### Added

- **Three new styles to download:** 3D clay (soft modelling clay with rounded forms), Cozy
  (hand-painted, warm and muted) and Isometric (small 3D objects seen from above at an angle, in
  clean flat colours). Find them under Settings > Appearance > Illustrations, in the list of
  downloads. Each is about 12 MB; drawings a style does not have yet keep the Classic style.

### Fixed

- **Forms keep their own drawing under a finish:** in the Flat style, finishes such as Matte,
  Dusk or Autumn painted over the whole form, so a robot or a cathedral became a flat shape. They
  are see-through again.

### Changed

- **More of every avatar in Flat:** eyes, brows, mouths, glasses, crowns, glows and more now line
  up with the rest of the face, so 972 of 975 drawings have a Flat version (was 898). The few
  parts still missing keep the Classic style.

## [0.4.0] - 2026-12-02

### Added

- **Flat drawings for the Journey:** every badge, trophy and class emblem, the trees of your forest
  in all four seasons, the garden's flowers, the skyline's buildings, the Pomodoro scenes and the
  quest map.
- **Flat drawings for the "How this works" cards** on every screen.
- **More Flat avatar parts:** 59 more eyes, mouths, accessories, finishes and other pieces for the
  people and forms you create. The Flat style now covers 898 of the app's 975 drawings; the rest
  still use the Classic style.

### Changed

- **Smaller downloads:** the guide's pictures inside the app are stored more compactly, with every
  pixel the same, so each download is about 5 MB smaller.

### Fixed

- **Simulacra's own icon in the taskbar.** On Windows the taskbar, Alt+Tab and the program file
  showed a blank default icon; on Linux the dock could not match the window to its icon.

### Updating from 0.3.0

Install the new version over the old one. Nothing in your vault or settings changes, and going back
to 0.3.0 works the same way. Coming from 0.2.0? Read the steps under 0.3.0 below first.

## [0.3.0] - 2026-11-30

### Added

- **Journey.** What you already do earns experience: levels, six attributes, six classes, 42 badges,
  15 trophies, daily and weekly quests and a branching story. Nothing is taken away for a day off.
  One switch in Settings › Journey hides all of it, and it never leaves your computer.
- **Pomodoro.** Work and break periods with a small timer in the title bar. Each finished period
  plants a tree in your forest.
- **Six ways to see your rhythm:** the classic grid, a forest, a garden, a skyline, a constellation
  and year rings.
- **Illustrations everywhere.** A new Flat style, drawn for every screen. Switch between styles
  (illustration packs) in Settings › Appearance, or install another one from a file.
- **Help where you need it.** A welcome tour, a "How this works" card on every screen (F1 brings it
  back) and small ? marks beside tricky controls.
- **The guide inside the app.** All its pages, with search, without the internet. Press Shift+F1.
- **A new guide for everyone,** on the website and in the app: plain words, from the first five
  minutes to expert, a picture on every page, in dark and light.
- **An app menu** (☰) in the title bar, and **right-click menus** on posts, documents, journal
  entries, tasks, review items, agents, places in the sidebar and the Mind Graph.
- **Downloads that start at once** from the website, and release files with names that stay the same.
- **Developer mode** (Settings › Advanced, off by default): lets programs on your own computer look
  at the window and operate it, with a secret token, for testing and screenshots.

### Changed

- **Menus are regrouped by what you want to do:** respond, think, study, organize, look, share, edit,
  who can read, delete. Every old action is still there.
- **Reduce motion** (Settings › Appearance) now applies to the whole app.
- **Newer AI models** are offered for Gemini and Claude. A model that 0.2.0 offered and
  that is no longer served (such as `gemini-1.5-flash`) is replaced with a current one by itself.
- Answers get more room, so that models that think before they answer no longer stop short.
- The command palette groups commands by topic and finds a screen after three letters of its name.
- "Developer options" is now called "Developer mode".
- The program is larger, because the illustrations and the guide are inside it.

### Fixed

- Problems an AI service reports (a blocked answer, an answer cut short, no picture) say why.
- The Agent Forge names the AI service that has no key, instead of showing a placeholder.
- A snapshot dropped on the open restore window, or an audio file dropped on the open voice note
  window, is used there.
- The first click after a start is no longer lost under the starting window.

### Security

- AI settings and picture requests never print a key in an error or a log.
- The encryption library is updated. Locked posts and snapshots made with 0.2.0 still open.

### Updating from 0.2.0

1. Make a snapshot first: Settings › Privacy & Data › Encrypted snapshot.
2. Close Simulacra and install the new version over the old one.
3. On the first start, the vault gets new tables for the Journey, filled from what you already wrote.
   Your posts, documents and other notes are not changed.

Going back to 0.2.0 is possible: it opens the updated vault and ignores the Journey. Settings that are
new in 0.3.0 are lost when 0.2.0 saves settings.

## [0.2.0] - 2026-11-25

See the [release notes](https://github.com/raitucarp/simulacra/releases/tag/v0.2.0).

[0.4.1]: https://github.com/raitucarp/simulacra/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/raitucarp/simulacra/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/raitucarp/simulacra/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/raitucarp/simulacra/releases/tag/v0.2.0
