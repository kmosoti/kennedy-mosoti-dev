# kennedy-mosoti-dev

Hexagonal Sans-I/O Rust workspace powering [kennedy.mosoti.dev](https://kennedy.mosoti.dev) and `/moiric` with Leptos `0.8.23` SSR, an optimized Rust/WASM interactive systems terminal, a pure `#![no_std]` graph layout engine, a deterministic simulation kernel, and a declarative NixOS `26.11` + Caddy `2.11.9` + Nomos + FabricO11y Spindle edge appliance. Zero handwritten client JavaScript, zero Python, and zero Brotli (`zstd` and `gzip` only).

## Workspace Layout

- `crates/graph-ir`: `#![no_std]` `VisualSpec` intermediate representation (`Layers`, `Pipeline`, `Matrix`, `Composite`, `Graph`) with duplicate-ID, dangling-edge, and Kahn cycle validation.
- `crates/layout-core`: `#![no_std]` deterministic layered DAG layout with barycenter crossing reduction, compact row-order preservation, viewport-driven `Right` to `Down` direction flipping, and outer-gutter polyline routing for wrapped sub-rows.
- `crates/sim-kernel`: `#![no_std]` pure state machine driving the staged rollout, pipe-buffer deadlock, and public `MoiricDev` repository models with an FNV-1a hash-chained ledger.
- `crates/web-ports`: `#![no_std]` trait boundaries and validated trace wire types (`CharacterBrain`, `RepoCatalog`, `UserTraceEvent`).
- `adapters/brain-fake`: Offline grounded responder emitting explicit `EvidenceClass` and pinned `CitationRef` IDs.
- `adapters/web-ui`: Leptos `0.8.23` SSR frontend rendering semantic zero-JS HTML/CSS and SVG baselines.
- `adapters/web-wasm`: Pure Rust/WASM client (`wasm-bindgen` + `web-sys`, `opt-level = "z"`, LTO, `wasm-opt -Oz`) driving the interactive terminal, the canvas scenes (planet, on-call game, project demos, server map), project cards, and ephemeral `/api/trace` events.
- `crates/web-server`: Axum `0.8` HTTP server serving SSR pages (`/` and `/moiric`), compiled WASM assets (`/pkg/*`), `/api/spec/{repo}`, `POST /api/ask`, `POST /api/trace`, HMAC-signed `/resume`, and `/healthz`, with an optional UDS FabricO11y Spindle telemetry sink.
- `xtask`: Pure Rust builder, resume link signer, and verifier (`build-wasm`, `verify`, `sign-resume`).
- `nix/` & `deploy/`: Declarative NixOS `26.11` edge module (`mosoti-edge.nix`), Nomos Canon definition, Spindle package derivation, sanitized example host (`nix/hosts/edge-example.nix`), VM end-to-end check, and hardened Caddy config.

## Quick Commands

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p web-wasm --target wasm32-unknown-unknown --locked
cargo run --locked -p xtask -- verify
```

To build the optimized WASM bundle and run locally:

```sh
cargo run -p xtask -- build-wasm
cargo run -p web-server
```

## Deploying

Keep real host modules under gitignored `nix/hosts/local/<host>.nix`, then run:

```sh
sh deploy/deploy-edge.sh <host> --url https://kennedy.mosoti.dev
```

The script builds `dist/static`, verifies `manifest.json` and `.zst`/`.gz` companions, runs Nix `caddy-validate` and `vm-edge-e2e`, switches via `nomos-cell nix-switch`, checks `nomos-cell trace` (`0 variance`) and live HTTP/bot/404 routes, and rolls back automatically on failure. Pass `--skip-vm` to skip the VM check or `--offload` to run `nomos-ctl` pre-flight planning.
