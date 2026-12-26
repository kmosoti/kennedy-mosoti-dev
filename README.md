# kennedy-mosoti-dev

Hexagonal Sans-I/O Rust workspace powering [kennedy.mosoti.dev](https://kennedy.mosoti.dev) and `/moiric` with Leptos `0.8.23` SSR, an optimized Rust/WASM interactive systems terminal, a pure `#![no_std]` graph layout engine, a deterministic simulation kernel, and a declarative NixOS `26.11` + Caddy `2.11.9` + Nomos + FabricO11y Spindle edge appliance. Zero handwritten client JavaScript, zero Python, and zero Brotli (`zstd` and `gzip` only).

## Workspace Layout

- `crates/graph-ir`: `#![no_std]` `VisualSpec` intermediate representation (`Layers`, `Pipeline`, `Matrix`, `Composite`, `Graph`) with duplicate-ID, dangling-edge, and Kahn cycle validation.
- `crates/layout-core`: `#![no_std]` deterministic layered DAG layout with barycenter crossing reduction, compact row-order preservation, viewport-driven `Right` to `Down` direction flipping, and outer-gutter polyline routing for wrapped sub-rows.
- `crates/sim-kernel`: `#![no_std]` pure state machine driving the staged rollout, pipe-buffer deadlock, and public `MoiricDev` repository models with an FNV-1a hash-chained ledger.
- `crates/web-ports`: `#![no_std]` trait boundaries and validated trace wire types (`CharacterBrain`, `RepoCatalog`, `UserTraceEvent`).
- `adapters/brain-fake`: Offline grounded responder emitting explicit `EvidenceClass` and pinned `CitationRef` IDs.
- `adapters/web-ui`: Leptos `0.8.23` SSR frontend rendering semantic zero-JS HTML/CSS and SVG baselines. Every color, size, corner and duration comes from `src/styles/tokens.css`, and `tests/design_rules.rs` keeps it that way.
- `adapters/web-wasm`: Pure Rust/WASM client (`wasm-bindgen` + `web-sys`, `opt-level = "z"`, LTO, `wasm-opt -Oz`) driving the interactive terminal, the canvas scenes (planet, on-call game, project demos, server map), project cards, and ephemeral `/api/trace` events.
- `crates/web-server`: Axum `0.8` HTTP server serving SSR pages (`/` and `/moiric`), compiled WASM assets (`/pkg/*`), `/api/spec/{repo}`, `POST /api/ask`, `POST /api/trace`, HMAC-signed `/resume`, and `/healthz`, with an optional UDS FabricO11y Spindle telemetry sink.
- `xtask`: Pure Rust builder, resume link signer, architecture verifier, and Spot Nix deployer (`build-wasm`, `verify`, `sign-resume`, `deploy`).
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

Nix builds the whole host, including the WASM bundle, and Nomos switches to it. Keep real host modules in gitignored `nix/hosts/local/<host>.nix`; reading the flake as `path:.` picks them up. `path:.` copies the whole folder into the Nix store, so keep `CARGO_TARGET_DIR` outside the repo or delete `target/` first.

### GCP Spot offload (recommended)

`xtask deploy` runs `nomos-ctl` budget/admission checks, stages only changed sources to GCS (`base-sources` and `prebuilt` caches are keyed on `flake.lock` and `Cargo.lock`), builds and tests on an ephemeral `IPV6_ONLY` Spot VM with automatic teardown, streams only non-upstream delta paths (`delta.nar.zst`) into the host, switches via `nomos-cell`, and rolls back automatically if post-switch health checks fail:

```sh
cargo run --locked -p xtask -- deploy --host <host> --dry-run
cargo run --locked -p xtask -- deploy --host <host>
```

### Direct local Nix build

```sh
# Optional: the Caddyfile check and the full VM test
nix build "path:.#checks.x86_64-linux.caddy-validate" "path:.#checks.x86_64-linux.vm-edge-e2e" --no-link

nix build "path:.#nixosConfigurations.<host>.config.system.build.toplevel"
nix copy --no-check-sigs --substitute-on-destination \
  --to "ssh://dev@<host>?compress=true&remote-program=/run/wrappers/bin/sudo%20/run/current-system/sw/bin/nix-store" ./result
ssh dev@<host> sudo nomos-cell nix-switch --toplevel "$(readlink -f result)"
```

Two minutes after a switch, Nomos asks Caddy for the site's health on a loopback-only port. If that fails, it switches back to the previous generation. It does this once per boot: after an undo, reboot the host (or remove `/run/nomos-deadman-attempted`) before deploying again, or the next switch has no safety net.

To build against local checkouts, add `--override-input nomos path:<dir>` and `--override-input fabrico11y path:<dir>`.
