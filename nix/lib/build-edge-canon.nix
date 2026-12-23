{ pkgs, nomos, rustToolchain }:

let
  cargoVendorDir = pkgs.rustPlatform.importCargoLock {
    lockFile = "${nomos}/Cargo.lock";
  };
in
pkgs.stdenv.mkDerivation {
  pname = "mosoti-edge-canon";
  version = "0.1.0";
  src = ../canon;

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
    ln -sfn "${nomos}" ./nomos
    cp "${nomos}/Cargo.lock" ./Cargo.lock
    chmod 644 ./Cargo.lock
    export CC="${pkgs.stdenv.cc}/bin/cc"
    export RUSTC="${rustToolchain}/bin/rustc"
  '';

  buildPhase = ''
    cargo build --release --offline --bin edge-canon
    ./target/release/edge-canon "$TMPDIR/canon-out"
  '';

  installPhase = ''
    mkdir -p "$out/bundle"
    install -Dm644 "$TMPDIR/canon-out/canon.cbor" "$out/canon.cbor"
    cp -r "$TMPDIR/canon-out/bundle/"* "$out/bundle/"
  '';
}
