{ pkgs }:

let
  rustVersion = "1.100.1";

  fetchRustTarball = component: sha256:
    pkgs.fetchurl {
      url = "https://static.rust-lang.org/dist/${component}-${rustVersion}-x86_64-unknown-linux-gnu.tar.xz";
      inherit sha256;
    };

  hostTarballs = [
    {
      src = fetchRustTarball "rustc" "e8e8f0a79da23a7526aea34f2da59e96ea8f51e4ef5e5a3831f71f41e63a495e";
      subdir = "rustc";
    }
    {
      src = fetchRustTarball "cargo" "f0a81f7ea2e3238e85fadb3b9f5bc03111ed368697a04dd350567f6ed836d638";
      subdir = "cargo";
    }
    {
      src = fetchRustTarball "rust-std" "27c6ff8ce7d6a968dc98c74e0c214a92a1e7b61d7c2b027189040bc649a4bdc1";
      subdir = "rust-std-x86_64-unknown-linux-gnu";
    }
  ];

  wasmStdTarball = {
    src = pkgs.fetchurl {
      url = "https://static.rust-lang.org/dist/rust-std-${rustVersion}-wasm32-unknown-unknown.tar.xz";
      sha256 = "8021de8ffd8f11cd1f745fc9ea3cb3f48f6f4de453684aea7fd6e6d75c37a1f1";
    };
    subdir = "rust-std-wasm32-unknown-unknown";
  };

  mkToolchain = pname: list: pkgs.stdenv.mkDerivation {
    inherit pname;
    version = rustVersion;
    dontUnpack = true;
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];
    installPhase = ''
      mkdir -p "$out"
      ${pkgs.lib.concatMapStringsSep "\n" (t: ''
        tar -xJf ${t.src} --strip-components=2 -C "$out" --wildcards '*/${t.subdir}/*'
      '') list}
    '';
  };

  # Host-only toolchain for spindle and edge-canon so WASM target changes do
  # not invalidate unrelated packages.
  rustToolchain = mkToolchain "mosoti-rust-toolchain" hostTarballs;
  rustWasmToolchain = mkToolchain "mosoti-rust-wasm-toolchain" (hostTarballs ++ [ wasmStdTarball ]);

  cargoVendorDir = pkgs.rustPlatform.importCargoLock {
    lockFile = ../../Cargo.lock;
  };

  cargoMeta = builtins.fromTOML (builtins.readFile ../../Cargo.toml);
in
{
  inherit rustToolchain rustWasmToolchain cargoVendorDir;

  mosoti-web = pkgs.stdenv.mkDerivation {
    pname = "mosoti-web";
    version = cargoMeta.workspace.package.version;
    # A `path:` flake also carries untracked files. Leave build output and
    # private host configs out of the package.
    src = pkgs.lib.fileset.toSource {
      root = ../..;
      fileset = pkgs.lib.fileset.unions [
        ../../Cargo.toml
        ../../Cargo.lock
        ../../adapters
        ../../crates
        ../../xtask
      ];
    };

    nativeBuildInputs = [
      rustWasmToolchain
      pkgs.pkg-config
      # Must match the `wasm-bindgen` version pinned in Cargo.toml.
      pkgs.wasm-bindgen-cli_0_2_130
      pkgs.binaryen
    ];

    buildInputs = [
      pkgs.zstd
    ];

    configurePhase = ''
      export HOME="$TMPDIR/home"
      export CARGO_HOME="$TMPDIR/cargo-home"
      mkdir -p "$HOME" "$CARGO_HOME"
      sed 's|directory = "cargo-vendor-dir"|directory = "${cargoVendorDir}"|g' \
        "${cargoVendorDir}/.cargo/config.toml" > "$CARGO_HOME/config.toml"
      export CC="${pkgs.stdenv.cc}/bin/cc"
      export RUSTC="${rustWasmToolchain}/bin/rustc"
    '';

    buildPhase = ''
      cargo build --release --frozen --offline -p web-server --bin web-server
      CARGO_NET_OFFLINE=true cargo run --release --frozen --offline -p xtask -- build-wasm
    '';

    installPhase = ''
      install -Dm755 target/release/web-server "$out/bin/web-server"
      mkdir -p "$out/share/mosoti-web/static"
      cp -r dist/static/* "$out/share/mosoti-web/static/"
    '';

    meta.mainProgram = "web-server";
  };
}
