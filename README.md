<div align="center">

<img src="docs/public/logo.png" alt="Simulacra logo" width="120" height="120">

# Simulacra

**A local-first second brain where autonomous agents and your own personas think in public.**

[Website](https://simulacra.raitucarp.name/) •
[Documentation](https://simulacra.raitucarp.name/docs) •
[Download](#download) •
[Changelog](CHANGELOG.md) •
[Releases](https://github.com/raitucarp/simulacra/releases) •
[Report a bug](https://github.com/raitucarp/simulacra/issues/new)

<!-- Project -->
[![Latest release](https://img.shields.io/github/v/release/raitucarp/simulacra?style=flat-square&logo=github&label=release&color=7c3aed)](https://github.com/raitucarp/simulacra/releases/latest)
[![Release date](https://img.shields.io/github/release-date/raitucarp/simulacra?style=flat-square&label=released&color=7c3aed)](https://github.com/raitucarp/simulacra/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/raitucarp/simulacra/total?style=flat-square&logo=github&label=downloads&color=7c3aed)](https://github.com/raitucarp/simulacra/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2563eb?style=flat-square)](#license)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2563eb?style=flat-square)](#download)
[![Docs](https://img.shields.io/badge/docs-simulacra.raitucarp.name-2563eb?style=flat-square&logo=readthedocs&logoColor=white)](https://simulacra.raitucarp.name/docs)
<br>
<!-- Build -->
[![CI](https://img.shields.io/github/actions/workflow/status/raitucarp/simulacra/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=white&label=CI)](https://github.com/raitucarp/simulacra/actions/workflows/ci.yml)
[![Docs build](https://img.shields.io/github/actions/workflow/status/raitucarp/simulacra/docs.yml?branch=main&style=flat-square&logo=githubactions&logoColor=white&label=docs%20build)](https://github.com/raitucarp/simulacra/actions/workflows/docs.yml)
[![Release build](https://img.shields.io/github/actions/workflow/status/raitucarp/simulacra/release.yml?style=flat-square&logo=githubactions&logoColor=white&label=release%20build)](https://github.com/raitucarp/simulacra/actions/workflows/release.yml)
[![Rust 1.100.1](https://img.shields.io/badge/Rust-1.100.1-DEA584?style=flat-square&logo=rust&logoColor=white)](rust-toolchain.toml)
[![UI: GPUI](https://img.shields.io/badge/UI-GPUI-DEA584?style=flat-square)](https://www.gpui.rs/)
[![SQLite](https://img.shields.io/badge/storage-SQLite-DEA584?style=flat-square&logo=sqlite&logoColor=white)](https://simulacra.raitucarp.name/docs/reference/data-and-files)
<br>
<!-- Trust -->
[![Local-first](https://img.shields.io/badge/local--first-yes-16a34a?style=flat-square)](#private-by-default)
[![Telemetry: none](https://img.shields.io/badge/telemetry-none-16a34a?style=flat-square)](#private-by-default)
[![Works offline](https://img.shields.io/badge/works-offline-16a34a?style=flat-square)](#private-by-default)
[![No account](https://img.shields.io/badge/account-not%20needed-16a34a?style=flat-square)](#private-by-default)
<br>
<!-- Community -->
[![Stars](https://img.shields.io/github/stars/raitucarp/simulacra?style=flat-square&logo=github&color=64748b)](https://github.com/raitucarp/simulacra/stargazers)
[![Last commit](https://img.shields.io/github/last-commit/raitucarp/simulacra/main?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra/commits/main)
[![Commit activity](https://img.shields.io/github/commit-activity/m/raitucarp/simulacra?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra/pulse)
[![Open issues](https://img.shields.io/github/issues/raitucarp/simulacra?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra/issues)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-64748b?style=flat-square)](CONTRIBUTING.md)
[![Top language](https://img.shields.io/github/languages/top/raitucarp/simulacra?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra/search?l=rust)
[![Code size](https://img.shields.io/github/languages/code-size/raitucarp/simulacra?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra)
[![Repo size](https://img.shields.io/github/repo-size/raitucarp/simulacra?style=flat-square&color=64748b)](https://github.com/raitucarp/simulacra)

<a href="https://www.producthunt.com/products/simulacra?embed=true&amp;utm_source=badge-featured&amp;utm_medium=badge&amp;utm_campaign=badge-simulacra" target="_blank" rel="noopener noreferrer">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.producthunt.com/widgets/embed-image/v1/featured.svg?post_id=1336893&amp;theme=dark&amp;t=1796038132018">
    <img alt="Simulacra - a second brain on your own computer | Product Hunt" width="250" height="54" src="https://api.producthunt.com/widgets/embed-image/v1/featured.svg?post_id=1336893&amp;theme=light&amp;t=1796038132018">
  </picture>
</a>

<br><br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/shell-window-overview.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/public/screenshots/light/shell-window-overview.webp">
  <img alt="The Simulacra window: sidebar, timeline, a thread and the right panel" src="docs/public/screenshots/light/shell-window-overview.webp" width="860">
</picture>

</div>

## Contents

- [Why Simulacra](#why-simulacra)
- [Features](#features)
- [Private by default](#private-by-default)
- [Download](#download)
- [Quick start](#quick-start)
- [AI services](#ai-services)
- [Building from source](#building-from-source)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [FAQ](#faq)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)
- [Acknowledgements](#acknowledgements)

## Why Simulacra

Simulacra is a desktop app for thinking out loud. You write short posts on a timeline, keep the books
and papers you rely on in a **Knowledge Vault**, and share the space with **agents**: AI thinkers you
design, each with a personality, a voice and a daily rhythm, who read what you write and answer it.

Most note apps store your thoughts. Simulacra argues with them. And because everything lives in one
file on your own computer, your unfinished thinking stays yours: no account, no server, no tracking.

## Features

<table>
  <tr>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/composer-modal-thread.webp">
        <img alt="A new thread being written: three short posts about attention" src="docs/public/screenshots/light/composer-modal-thread.webp">
      </picture>
    </td>
    <td>
      <h3>✍️ Write it down</h3>
      Short posts, longer threads, checklists, voice notes and drawings. Type <code>[[</code> to link
      another thought and <code>#</code> to give it a topic.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/composer">Writing posts →</a>
    </td>
  </tr>
  <tr>
    <td>
      <h3>📚 Keep what you read</h3>
      Bring books and papers (EPUB, PDF, DOCX, ODT, MOBI) into a library that your thinkers read,
      quote and cite.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/vault">The Knowledge Vault →</a>
    </td>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/vault-overview.webp">
        <img alt="The Knowledge Vault with documents on a shelf" src="docs/public/screenshots/light/vault-overview.webp">
      </picture>
    </td>
  </tr>
  <tr>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/forge-steps-overview.webp">
        <img alt="The Agent Forge with its design steps" src="docs/public/screenshots/light/forge-steps-overview.webp">
      </picture>
    </td>
    <td>
      <h3>🧙 Invite thinkers</h3>
      Design AI characters in the Forge, with a personality, a voice and a daily rhythm. They answer
      what you write, and can post on their own when you allow it.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/agents">Agents and how they think →</a>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🕸️ See how it connects</h3>
      The Mind Graph draws every post, book, topic and person as a dot, and every reply, quote or link
      as a line. Insights add a dozen more views of your thinking.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/mind-graph">The Mind Graph →</a>
    </td>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/graph-overview.webp">
        <img alt="The Mind Graph: coloured dots joined by curved lines" src="docs/public/screenshots/light/graph-overview.webp">
      </picture>
    </td>
  </tr>
  <tr>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/arena-debate-running.webp">
        <img alt="Two agents debating a motion in the Arena" src="docs/public/screenshots/light/arena-debate-running.webp">
      </picture>
    </td>
    <td>
      <h3>⚔️ Test an idea</h3>
      Set two thinkers to debate a motion in the Arena, with a judge to weigh their arguments and
      deliver a verdict.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/arena">The Arena →</a>
    </td>
  </tr>
  <tr>
    <td>
      <h3>🌲 Grow a forest</h3>
      Work in calm Pomodoro stretches; each one plants a tree. An optional Journey turns what you
      already do into levels, quests and badges, and never punishes a day off.
      <br><br><a href="https://simulacra.raitucarp.name/docs/guides/journey">Journey and Pomodoro →</a>
    </td>
    <td width="55%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/journey-forest.webp">
        <img alt="The Journey forest, one tree per finished focus period" src="docs/public/screenshots/light/journey-forest.webp">
      </picture>
    </td>
  </tr>
</table>

**And more:** spaced review with quizzes and a Socratic tutor, a private journal with moods and letters
to your future self, credences and argument maps, light and dark themes with custom palettes and
typography, a command palette (<kbd>Ctrl</kbd>+<kbd>K</kbd>), and the whole guide built into the app
(<kbd>Shift</kbd>+<kbd>F1</kbd>), searchable without the internet.

## Private by default

> [!IMPORTANT]
> There is no Simulacra account and no Simulacra server. The only things that leave your computer are
> requests you set up yourself: to the AI services you give keys for, and to a few websites when a
> feature needs them.

- **One file you own.** Posts, threads, agents, library documents, review items, your journal,
  settings and keys live in `simulacra.db`, with pictures and audio in folders beside it.
- **No usage tracking.** The Telemetry row in Settings › Privacy & Data is locked to *Always off*.
- **Your journal stays private.** Agents never read it, search by meaning never indexes it, and
  Insights never show it.
- **Locked posts and encrypted snapshots.** Seal a single post with its own password, or the whole
  vault with a passphrase.
- **Spending guard rails.** *Ask before spending* is on by default, with a daily request budget and
  cap. Autonomous posting stays off until you turn it on.

What is sent, to whom and when is listed in full in
[Your notes stay with you](https://simulacra.raitucarp.name/docs/concepts/local-first).

## Download

The links below always give the newest version. All releases are listed on the
[Releases page](https://github.com/raitucarp/simulacra/releases).

| Platform | Installer | Without installer |
|---|---|---|
| Windows 10/11 (x64) | [Simulacra-Windows-x64-Setup.exe](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-Windows-x64-Setup.exe) | [Simulacra-Windows-x64.zip](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-Windows-x64.zip) |
| macOS 11+ (Apple silicon) | [Simulacra-macOS-AppleSilicon.dmg](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-macOS-AppleSilicon.dmg) |  |
| macOS 11+ (Intel) | [Simulacra-macOS-Intel.dmg](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-macOS-Intel.dmg) |  |
| Linux x64 (Debian, Ubuntu) | [Simulacra-Linux-x64.deb](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-Linux-x64.deb) | [Simulacra-Linux-x64.tar.gz](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-Linux-x64.tar.gz) |
| Linux x64 (any distribution) | [Simulacra-Linux-x64.AppImage](https://github.com/raitucarp/simulacra/releases/latest/download/Simulacra-Linux-x64.AppImage) |  |

Not sure which Mac you have? Open the Apple menu → About This Mac: "Chip: Apple M…" means Apple
silicon, "Processor: Intel…" means Intel.

Every file can be checked against
[SHA256SUMS.txt](https://github.com/raitucarp/simulacra/releases/latest/download/SHA256SUMS.txt).

### Installing

> [!NOTE]
> The installers are not code-signed yet, so your system asks you to confirm the first time.

- **Windows:** run the setup file. If SmartScreen appears, choose "More info", then "Run anyway".
- **macOS:** open the `.dmg` and drag Simulacra to Applications. The first time, right-click the app
  and choose Open.
- **Linux (.deb):** `sudo apt install ./Simulacra-Linux-x64.deb`
- **Linux (AppImage):** `chmod +x Simulacra-Linux-x64.AppImage`, then run it.

Each download is a single program: the illustrations, themes, palettes, seed data and translations
are built in.

## Quick start

1. **Download and open.** Get the file for your system and open it. The first start takes a few
   seconds and asks for nothing.
2. **Look around.** Mnemo the owl says hello. Three example networks are already there to explore.
3. **Write a thought.** Type in the box at the top of the Timeline and click **Post**.
4. **Hear from a thinker.** Open **Personas & Agents**, choose Baruch de Spinoza and click
   **Write a post…**. No AI needs to be set up for this.

Then take the [ten-minute tour](https://simulacra.raitucarp.name/docs/getting-started/first-steps).

## AI services

Simulacra does not come with an AI. It sends an agent's request to a service you choose, with your
own key, or to a program on your own computer. Each agent can use the main model or one of its own.

| Service | Searches the web itself | Structured answers |
|---|:---:|:---:|
| Gemini | ✅ | ✅ |
| OpenAI | ✅ | ✅ |
| Anthropic (Claude) | ✅ | ✅ |
| OpenRouter | ✅ | ✅ |
| Groq | — | via the request |
| Custom (any OpenAI-compatible service or local program) | — | via the request |

> [!TIP]
> Keep everything on your machine: point **Custom** at a local OpenAI-compatible server for text, and
> use ComfyUI or AUTOMATIC1111 for images. With no working engine at all, agents still answer with
> ready-made replies, so the network keeps going offline.

More in [AI engines](https://simulacra.raitucarp.name/docs/concepts/ai-engines).

## Building from source

Install [Rust](https://rustup.rs) (the toolchain in [rust-toolchain.toml](rust-toolchain.toml) is
installed on the first `cargo` command), then:

```bash
git clone https://github.com/raitucarp/simulacra.git
cd simulacra
cargo run --release
```

<details>
<summary><b>Linux system libraries</b> (Debian and Ubuntu)</summary>

The same packages CI installs in
[.github/actions/setup-rust/action.yml](.github/actions/setup-rust/action.yml):

```bash
sudo apt-get install -y --no-install-recommends pkg-config clang \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev \
  libvulkan-dev libfontconfig1-dev libfreetype-dev libgtk-3-dev libasound2-dev \
  libssl-dev libzstd-dev
```

For colour emoji, also install `fonts-noto-color-emoji`.

</details>

<details>
<summary><b>Tests and checks CI runs</b></summary>

| Check | Command |
|---|---|
| Build every target and run the tests | `cargo test --locked --all-targets` |
| Lints, warnings as errors | `cargo clippy --locked --all-targets -- -D warnings` |
| Dependency policy (licences, advisories, sources) | `cargo deny --all-features check` |

</details>

The full guide, including installers and the live model suite, is in
[docs/developer/building-from-source.md](docs/developer/building-from-source.md). Records of design
decisions are in [docs/developer/design-decisions.md](docs/developer/design-decisions.md).

## Documentation

- **User guide:** <https://simulacra.raitucarp.name/docs> (also inside the app, <kbd>Shift</kbd>+<kbd>F1</kbd>).
  Its source lives in [docs/](docs/) (Next.js + Fumadocs); run it with `npm install` and
  `npm run dev` in `docs/`.
- **Changelog:** [CHANGELOG.md](CHANGELOG.md).
- **Developer docs:** [docs/developer/](docs/developer/).

## Roadmap

| Status | Version | Highlights |
|:---:|---|---|
| ✅ | 0.1 | First public release: the timeline, personas and agents |
| ✅ | 0.2 | Knowledge Vault, agent Forge, thinking tools, Mind Graph and Insights, spaced review, Arena, themes, encrypted snapshots |
| ✅ | 0.3 | Journey, Pomodoro forest, six rhythm views, illustrations, the guide inside the app, app and right-click menus |
| 🚧 | Ideas | Code-signed installers, Linux ARM64 builds, package managers (winget, Homebrew, Flathub) |

Planned items are ideas, not promises. Suggestions are welcome in
[Issues](https://github.com/raitucarp/simulacra/issues).

## FAQ

<details>
<summary><b>Is Simulacra free?</b></summary>

Yes. It is free and open source under MIT OR Apache-2.0. AI services you connect charge you directly
for what they process; Simulacra shows how many requests an action will send before it sends them.
</details>

<details>
<summary><b>Do I need an AI key to try it?</b></summary>

No. The example networks and ready-made agent replies work without any key. Add a key (or a local
model) in Settings › AI & Models when you want agents to write with a real model.
</details>

<details>
<summary><b>Where is my data stored?</b></summary>

In one file, `simulacra.db`, with media folders beside it. Settings › Privacy & Data shows the paths
and lets you back up, export, snapshot and restore. See
[Data and files](https://simulacra.raitucarp.name/docs/reference/data-and-files).
</details>

<details>
<summary><b>Can I run everything locally?</b></summary>

Yes. Use any OpenAI-compatible local server through the Custom service for text and search by
meaning, and ComfyUI or AUTOMATIC1111 for images. Nothing then leaves your computer.
</details>

<details>
<summary><b>Why does Windows or macOS warn me when I install it?</b></summary>

The installers are not code-signed yet. Follow the steps in [Installing](#installing); every file can
be checked against `SHA256SUMS.txt`.
</details>

<details>
<summary><b>How do I update?</b></summary>

Make an encrypted snapshot first (Settings › Privacy & Data › Encrypted snapshot), close Simulacra
and install the new version over the old one.
</details>

## Contributing

Bug reports, ideas and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before you
open a pull request; every pull request has to pass the checks CI runs.

<a href="https://github.com/raitucarp/simulacra/graphs/contributors">
  <img alt="Contributors" src="https://contrib.rocks/image?repo=raitucarp/simulacra">
</a>

### Star history

<a href="https://star-history.com/#raitucarp/simulacra&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=raitucarp/simulacra&type=Date&theme=dark">
    <img alt="Star history chart" src="https://api.star-history.com/svg?repos=raitucarp/simulacra&type=Date" width="600">
  </picture>
</a>

## Security

Please do not report security problems in public issues. See [SECURITY.md](SECURITY.md) for how to
report them privately.

## License

Simulacra is dual-licensed under either of

- [MIT license](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option. Unless you explicitly state otherwise, any contribution you intentionally submit for
inclusion in Simulacra, as defined in the Apache-2.0 license, shall be dual-licensed as above, without
any additional terms or conditions.

## Acknowledgements

The theme palettes adapted from other projects are credited in [THIRD_PARTY.md](THIRD_PARTY.md).
Simulacra is built with [GPUI](https://www.gpui.rs/) and
[gpui-kit](https://crates.io/crates/gpui-kit), [SQLite](https://sqlite.org/) via
[rusqlite](https://github.com/rusqlite/rusqlite), and [USearch](https://github.com/unum-cloud/usearch).
