# Security policy

## Supported versions

Security fixes go into the newest release. Please update to the
[latest version](https://github.com/raitucarp/simulacra/releases/latest) before reporting.

| Version | Supported |
|---|:---:|
| 0.3.x | ✅ |
| < 0.3 | ❌ |

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Report it privately through GitHub:
[Report a vulnerability](https://github.com/raitucarp/simulacra/security/advisories/new).

Include what is affected, how to reproduce it, and what an attacker could do with it. Never include
real API keys or someone's notes file.

You can expect an acknowledgement within a few days. Once a fix is released, the advisory is
published and you are credited, unless you prefer otherwise.

## Scope

Simulacra runs on your own computer and has no server. Useful reports include, for example:

- an API key appearing in a log, an error, an export bundle or a request to the wrong service;
- a locked post, an encrypted snapshot or the private journal becoming readable without its
  password or passphrase, or reaching agents, search or previews;
- a crafted document, snapshot, theme, illustration pack or link preview that runs code or writes
  outside its folder;
- the developer-mode API (off by default) being reachable without its token.

The notes file `simulacra.db` itself is not encrypted, by design; see
[Your notes stay with you](https://simulacra.raitucarp.name/docs/concepts/local-first).
