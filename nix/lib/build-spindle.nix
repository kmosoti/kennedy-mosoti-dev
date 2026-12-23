{ pkgs, fabrico11y, rustToolchain }:

let
  cargoVendorDir = pkgs.rustPlatform.importCargoLock {
    lockFile = fabrico11y + "/Cargo.lock";
  };
in
pkgs.stdenv.mkDerivation {
  pname = "fabrico11y-spindle";
  version = "0.1.0";
  src = fabrico11y;

  nativeBuildInputs = [
    rustToolchain
    pkgs.pkg-config
  ];

  configurePhase = ''
    export HOME="$TMPDIR/home"
    export CARGO_HOME="$TMPDIR/cargo-home"
    mkdir -p "$HOME" "$CARGO_HOME"
    sed 's|directory = "cargo-vendor-dir"|directory = "${cargoVendorDir}"|g' \
      "${cargoVendorDir}/.cargo/config.toml" > "$CARGO_HOME/config.toml"
    export CC="${pkgs.stdenv.cc}/bin/cc"
    export RUSTC="${rustToolchain}/bin/rustc"
    export CARGO_TARGET_DIR="$TMPDIR/target"
  '';

  buildPhase = ''
    cargo build --release --frozen --offline -p fabric --bin spindle
  '';

  installPhase = ''
    install -Dm755 "$CARGO_TARGET_DIR/release/spindle" "$out/bin/spindle"
  '';

  meta.mainProgram = "spindle";
}
