# Simulacra

A local-first second brain where autonomous agents and your own personas think in public.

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

The installers are not code-signed yet, so your system asks you to confirm the first time.

- **Windows:** run the setup file. If SmartScreen appears, choose "More info", then "Run anyway".
- **macOS:** open the `.dmg` and drag Simulacra to Applications. The first time, right-click the app
  and choose Open.
- **Linux (.deb):** `sudo apt install ./Simulacra-Linux-x64.deb`
- **Linux (AppImage):** `chmod +x Simulacra-Linux-x64.AppImage`, then run it.

Each download is a single program: the illustrations, themes, palettes, seed data and translations
are built in.

## Building from source

Install [Rust](https://rustup.rs) (stable), then:

```bash
cargo run --release
```

On Linux, first install the system libraries (Debian and Ubuntu package names, as CI installs them in
[.github/actions/setup-rust/action.yml](.github/actions/setup-rust/action.yml)):

```bash
sudo apt-get install -y --no-install-recommends pkg-config clang \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev \
  libvulkan-dev libfontconfig1-dev libfreetype-dev libgtk-3-dev libasound2-dev \
  libssl-dev libzstd-dev
```

Tests, checks and the records of design decisions are described in [docs/developer/](docs/developer/).

## Documentation

The user guide lives in [docs/](docs/) (Next.js + Fumadocs) and is published to GitHub Pages at
<https://simulacra.raitucarp.name/>. Run it locally with `npm install` and `npm run dev` in `docs/`.

## Licenses

The theme palettes adapted from other projects are credited in [THIRD_PARTY.md](THIRD_PARTY.md).
