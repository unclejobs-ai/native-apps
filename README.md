# native-apps

Native macOS apps around Crewboard, written in Rust with [GPUI](https://www.gpui.rs) and gpui-kit. Crewboard stays the hub and source of truth; every app reads and writes through Crewboard's HTTP API on `127.0.0.1:3700`.

![Frame, light and dark](shots/frame-light.png)

| App | What it is | State |
|---|---|---|
| **Frame** (`apps/frame`) | An Explorer-like reader for Crewboard's Library: one document as native Markdown, Original / 한국어 toggle through Crewboard's translate endpoint, outline search with Hangul IME. | Tracer |
| **Inkwake** (`apps/inkwake`) | A writing page with two pens. | Empty themed window |
| **Folio** (`apps/folio`) | Notes with runnable blocks; `crates/folio-runner` will run them in a sandbox (plan in its README). | Empty themed window |

## Crates
- `crates/ds` (`native-ds`): design tokens. `src/generated.rs` is a 1:1 port of Crewboard's `tokens.css` (Quiet) and `motion.ts`, made by `scripts/gen-tokens.py`; `TOKENS-MAP.md` maps each CSS variable to its Rust constant and gpui-kit field. Each app has its own `AppTheme` (light + dark palette, control metrics) as a small override of the shared base, and screens take every colour and size from it.
- `crates/core` (`native-core`): app shell, Crewboard API client (`X-Crewboard-Token` from the macOS Keychain), `frame://` / `inkwake://` / `folio://` links, settings, perf helpers, plus a mock Crewboard and an off-screen renderer for tests (`test-support` feature).
- `crates/folio-runner`: stub of Folio's sandboxed block runner.

## Build and test
```sh
cargo build --release -p frame
cargo test --workspace --features native-core/test-support   # unit + UI tests (no window shown)
cargo test -p frame --test shots                              # off-screen PNGs into shots/
cargo test --release -p frame --test perf                     # writes PERF.md
```
Save the Crewboard token once in Keychain (you type it at the prompt):
`security add-generic-password -U -s ai.unclejobs.crewboard -a X-Crewboard-Token -w`.
Then run `frame <library-doc-id>` or `frame frame://doc/<id>` (the URL scheme is registered once the app ships as a bundle).

Performance budgets and the latest numbers are in [PERF.md](PERF.md).

## Licence
Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
