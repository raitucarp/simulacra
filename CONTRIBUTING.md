# Contributing to Simulacra

Thank you for helping. Bug reports, ideas, documentation fixes and code are all welcome.

## Reporting bugs and suggesting ideas

- Search [existing issues](https://github.com/raitucarp/simulacra/issues) first.
- For a bug, include your operating system, the Simulacra version (from the app menu ☰ › About),
  what you did, what you expected and what happened. Screenshots help.
- Never paste API keys, your `simulacra.db` or private notes into an issue.
- Security problems go through [SECURITY.md](SECURITY.md), not public issues.

## Working on the code

Build and run instructions, the Linux libraries and the full list of checks are in
[docs/developer/building-from-source.md](docs/developer/building-from-source.md).

Use a scratch vault while you work, so your real one is never touched:

```bash
mkdir scratch
SIMULACRA_DB_PATH="$PWD/scratch/simulacra.db" cargo run
```

Before you open a pull request, run the checks CI runs:

```bash
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo deny --all-features check
```

CI also fails a build that prints any compiler warning.

## Pull requests

- Keep each pull request to one change, and describe what it changes for people who use Simulacra.
- Add or update tests for behaviour you change.
- If the change is visible to users, add a line under an `## [Unreleased]` heading at the top of
  [CHANGELOG.md](CHANGELOG.md) (create it if it is missing) and update the guide in `docs/content/docs/` (see `docs/WRITING.md`).
- Larger design choices are recorded in
  [docs/developer/design-decisions.md](docs/developer/design-decisions.md); open an issue to discuss
  one before writing a lot of code.

## License

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in
Simulacra, as defined in the Apache-2.0 license, shall be dual-licensed under
[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), without any additional terms or conditions.
