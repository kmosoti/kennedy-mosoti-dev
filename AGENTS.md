# AGENTS.md

Operational contract for coding agents working in `kennedy-mosoti-dev`. Human contributors follow the same rules via [CONTRIBUTING.md](CONTRIBUTING.md).

## Mission & Architecture

`kennedy-mosoti-dev` powers `https://kennedy.mosoti.dev` and `/moiric` using a standalone Rust `1.100.0` (Edition `2024`, `#![forbid(unsafe_code)]`) hexagonal Sans-I/O workspace with Leptos `0.8.23` SSR, an optimized Rust/WASM client (`wasm-bindgen` + `web-sys`), Axum `0.8`, and a hardened NixOS `26.11` + Caddy `2.11.9` + Nomos + FabricO11y Spindle edge module.

Dependency direction points strictly inward (`runtime` -> `adapters` -> `ports` -> `core`):

- **Inner Core (`#![no_std]` + `alloc`):** `crates/graph-ir`, `crates/layout-core`, `crates/sim-kernel`. Zero I/O, zero clocks, zero randomness, zero UI/web crates.
- **Ports (`#![no_std]` + `alloc`):** `crates/web-ports`. Typed traits and wire models for `CharacterBrain`, `RepoCatalog`, and `UserTraceEvent`.
- **Adapters:** `adapters/brain-fake` (offline grounded responder), `adapters/web-ui` (Leptos `0.8.23` SSR markup and CSS), `adapters/web-wasm` (Rust/WASM client driving the terminal, animations, Tier 1 DOM reflow, Tier 2 SVG layout, and `/api/trace` emission).
- **Runtime / Gates / Infra:** `crates/web-server` (Axum `0.8`, HMAC-signed `/resume`, UDS Spindle client, `zstd`/`gzip`), `xtask` (`build-wasm`, `verify`, `sign-resume`), `deploy/`, and `nix/`.

## Hard Rules

1. **Zero Brotli:** Never enable `brotli` or `brotli-decompressor` anywhere in `Cargo.toml`, `Cargo.lock`, or `deploy/Caddyfile`. HTTP compression uses `zstd` and `gzip` only.
2. **Zero handwritten client JS:** Client interactivity and animations compile from `adapters/web-wasm` via `cargo run -p xtask -- build-wasm` (`--profile wasm-release` + `wasm-bindgen` + `wasm-opt -Oz`).
3. **Zero Python:** All tooling, serving, and checks are pure Rust, Nix, or standard POSIX shell utilities.
4. **Privacy & Contract §6 (STRICT):** Never commit client names, client environment figures, live host IPs/MACs, Tailscale ULA prefixes or MagicDNS names, private keys, resume PDFs, or personal workstation home paths. Keep real host configs under gitignored `/nix/hosts/local/`.
5. **VCS Workflow (Single-Branch `main` + Stacked `jj`):** Colocated Jujutsu (`jj`). Use linear stacked branches (`stack/<topic>/01-...`). Do not force-push or push directly to `main`; `@kennmosoti-maker` opens PRs for `@kmosoti` review (`CODEOWNERS: * @kmosoti`).

## Verification Commands

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p web-wasm --target wasm32-unknown-unknown --locked
cargo run --locked -p xtask -- verify
```
