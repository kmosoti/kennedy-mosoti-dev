# AGENTS.md

Operational contract for coding agents working in `kennedy-mosoti-dev`. Human contributors follow the same rules via [CONTRIBUTING.md](CONTRIBUTING.md).

## Mission & Architecture

`kennedy-mosoti-dev` powers `https://kennedy.mosoti.dev` and `/moiric` using a standalone Rust `1.100.0` (Edition `2024`, `#![forbid(unsafe_code)]`) hexagonal Sans-I/O workspace with Leptos `0.8.23` SSR, an optimized Rust/WASM client (`wasm-bindgen` + `web-sys`), Axum `0.8`, and a hardened NixOS `26.11` + Caddy `2.11.9` + Nomos + FabricO11y Spindle edge module.

Dependency direction points strictly inward (`runtime` -> `adapters` -> `ports` -> `core`):

- **Inner Core (`#![no_std]` + `alloc`):** `crates/graph-ir`, `crates/layout-core`, `crates/sim-kernel`. Zero I/O, zero clocks, zero randomness, zero UI/web crates.
- **Ports (`#![no_std]` + `alloc`):** `crates/web-ports`. Typed traits and wire models for `CharacterBrain`, `RepoCatalog`, and `UserTraceEvent`.
- **Adapters:** `adapters/brain-fake` (offline grounded responder), `adapters/web-ui` (Leptos `0.8.23` SSR markup and CSS), `adapters/web-wasm` (Rust/WASM client driving the terminal, canvas scenes, project cards, and `/api/trace` emission).
- **Runtime / Gates / Infra:** `crates/web-server` (Axum `0.8`, HMAC-signed `/resume`, UDS Spindle client, `zstd`/`gzip`), `xtask` (`build-wasm`, `verify`, `sign-resume`, `deploy`), `deploy/`, and `nix/`.

## Hard Rules

1. **Zero Brotli:** Never enable `brotli` or `brotli-decompressor` anywhere in `Cargo.toml`, `Cargo.lock`, or `deploy/Caddyfile`. HTTP compression uses `zstd` and `gzip` only.
2. **Zero handwritten client JS:** Client interactivity and animations compile from `adapters/web-wasm` via `cargo run -p xtask -- build-wasm` (`--profile wasm-release` + `wasm-bindgen` + `wasm-opt -Oz`).
3. **Zero Python:** All tooling, serving, and checks are pure Rust, Nix, or standard POSIX shell utilities.
4. **Privacy & Contract §6 (STRICT):** Never commit client names, client environment figures, live host IPs/MACs, Tailscale ULA prefixes or MagicDNS names, private keys, resume PDFs, or personal workstation home paths. Keep real host configs under gitignored `/nix/hosts/local/`.
5. **VCS & Dual-Account PR Workflow (Single-Branch `main` + Stacked `jj`):** Colocated Jujutsu (`jj`). Use linear stacked branches (`stack/<topic>/01-...`). Do not force-push or push directly to `main`. Automated/agent branches MUST push via SSH and open PRs as `@kennmosoti-maker` (restoring `gh` auth to `@kmosoti` on exit) so `@kmosoti` approves and rebase-merges in a single CI pass (`CODEOWNERS: * @kmosoti`).
6. **Workflow Files & Action Pins:** CI and release workflows live in `.github/workflows/workspace-checks.yml` and `.github/workflows/release-artifacts.yml` (never legacy `ci.yml`). Every `uses:` action must be pinned to a 40-hex commit SHA and pass `zizmor`, `actionlint`, and `xtask verify`.

## Verification Commands

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p web-wasm --target wasm32-unknown-unknown --locked
cargo run --locked -p xtask -- verify --require-cargo-deny
zizmor .github/workflows
actionlint
```
