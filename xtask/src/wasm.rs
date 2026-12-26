use crate::{find_tool, short_sha256, workspace_root};
use flate2::Compression;
use flate2::write::GzEncoder;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// WebAssembly features that every current browser supports. `--all-features`
/// lets newer `wasm-opt` releases emit encodings that browsers reject.
const WASM_FEATURES: [&str; 7] = [
    "--mvp-features",
    "--enable-mutable-globals",
    "--enable-sign-ext",
    "--enable-nontrapping-float-to-int",
    "--enable-bulk-memory",
    "--enable-reference-types",
    "--enable-multivalue",
];

fn write_precompressed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))?;

    let zst_bytes = zstd::bulk::compress(bytes, 19).map_err(|e| format!("zstd compress: {e}"))?;
    let zst_path = path.with_file_name(format!(
        "{}.zst",
        path.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&zst_path, zst_bytes).map_err(|e| format!("write {}: {e}", zst_path.display()))?;

    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    enc.write_all(bytes)
        .map_err(|e| format!("gzip write: {e}"))?;
    let gz_bytes = enc.finish().map_err(|e| format!("gzip finish: {e}"))?;
    let gz_path = path.with_file_name(format!(
        "{}.gz",
        path.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&gz_path, gz_bytes).map_err(|e| format!("write {}: {e}", gz_path.display()))?;
    Ok(())
}

pub(crate) fn cmd_build_wasm() -> ExitCode {
    let root = workspace_root();
    let target_dir = env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| root.join("target"));
    let pkg_dir = root.join("dist/pkg");
    let static_dir = root.join("dist/static");
    let _ = fs::remove_dir_all(&pkg_dir);
    let _ = fs::remove_dir_all(&static_dir);
    if let Err(e) = fs::create_dir_all(&pkg_dir) {
        eprintln!("mkdir {}: {e}", pkg_dir.display());
        return ExitCode::FAILURE;
    }
    if let Err(e) = fs::create_dir_all(&static_dir) {
        eprintln!("mkdir {}: {e}", static_dir.display());
        return ExitCode::FAILURE;
    }

    let cargo = env::var("CARGO").unwrap_or_else(|_| String::from("cargo"));
    let status = Command::new(&cargo)
        .current_dir(&root)
        .args([
            "build",
            "--profile",
            "wasm-release",
            "-p",
            "web-wasm",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .status();
    if !matches!(status, Ok(s) if s.success()) {
        eprintln!("cargo wasm build failed");
        return ExitCode::FAILURE;
    }

    let raw_wasm = target_dir.join("wasm32-unknown-unknown/wasm-release/web_wasm.wasm");
    let bindgen = find_tool(
        "wasm-bindgen",
        ".cache/cargo-leptos/wasm-bindgen-0.2.130/wasm-bindgen-0.2.130/wasm-bindgen-0.2.130-x86_64-unknown-linux-musl/wasm-bindgen",
    );
    let Some(bindgen_bin) = bindgen else {
        eprintln!("wasm-bindgen binary not found");
        return ExitCode::FAILURE;
    };
    let status = Command::new(&bindgen_bin)
        .args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(&pkg_dir)
        .arg(&raw_wasm)
        .status();
    if !matches!(status, Ok(s) if s.success()) {
        eprintln!("wasm-bindgen failed");
        return ExitCode::FAILURE;
    }

    let bg_wasm = pkg_dir.join("web_wasm_bg.wasm");
    if let Some(opt_bin) = find_tool(
        "wasm-opt",
        ".cache/cargo-leptos/wasm-opt-version_123/wasm-opt-version_123/binaryen-version_123/bin/wasm-opt",
    ) {
        let opt_out = pkg_dir.join("web_wasm_bg.wasm.opt");
        let ok = Command::new(&opt_bin)
            .arg("-Oz")
            .args(WASM_FEATURES)
            .arg("-o")
            .arg(&opt_out)
            .arg(&bg_wasm)
            .status();
        if matches!(ok, Ok(s) if s.success()) {
            let _ = fs::rename(&opt_out, &bg_wasm);
            println!("wasm-opt -Oz applied");
        }
    }

    let init_js = "import init from '/pkg/web_wasm.js';\ninit();\n";
    if let Err(e) = fs::write(pkg_dir.join("init.js"), init_js) {
        eprintln!("write init.js: {e}");
        return ExitCode::FAILURE;
    }

    // Content-hashed precompressed static assets for Caddy direct sendfile serving.
    let wasm_bytes = fs::read(&bg_wasm).expect("read web_wasm_bg.wasm");
    let js_bytes = fs::read(pkg_dir.join("web_wasm.js")).expect("read web_wasm.js");
    let font_bytes = fs::read(root.join("crates/web-server/assets/inconsolata.woff2"))
        .expect("read inconsolata.woff2");
    let font_sans_bytes = fs::read(root.join("crates/web-server/assets/schibsted-grotesk.woff2"))
        .expect("read schibsted-grotesk.woff2");

    let wasm_name = format!("web_wasm_bg.{}.wasm", short_sha256(&wasm_bytes));
    let js_name = format!("web_wasm.{}.js", short_sha256(&js_bytes));
    let font_name = format!("inconsolata.{}.woff2", short_sha256(&font_bytes));
    let font_sans_name = format!("schibsted-grotesk.{}.woff2", short_sha256(&font_sans_bytes));
    let hashed_init_src = format!(
        "import init from '/static/{js_name}';\ninit({{ module_or_path: '/static/{wasm_name}' }});\n"
    );
    let init_name = format!("init.{}.js", short_sha256(hashed_init_src.as_bytes()));

    for (name, bytes) in [
        (&wasm_name, wasm_bytes.as_slice()),
        (&js_name, js_bytes.as_slice()),
        (&init_name, hashed_init_src.as_bytes()),
        (&font_name, font_bytes.as_slice()),
        (&font_sans_name, font_sans_bytes.as_slice()),
    ] {
        if let Err(e) = write_precompressed(&static_dir.join(name), bytes) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    }

    let manifest = format!(
        "{{\"init_js\":\"/static/{init_name}\",\"font_woff2\":\"/static/{font_name}\",\"font_sans_woff2\":\"/static/{font_sans_name}\",\"wasm\":\"/static/{wasm_name}\",\"wasm_js\":\"/static/{js_name}\"}}\n"
    );
    if let Err(e) = fs::write(static_dir.join("manifest.json"), manifest) {
        eprintln!("write manifest.json: {e}");
        return ExitCode::FAILURE;
    }

    let size = wasm_bytes.len();
    let zst_size = fs::metadata(static_dir.join(format!("{wasm_name}.zst")))
        .map(|m| m.len())
        .unwrap_or(0);
    println!(
        "built WASM bundle (raw = {size} bytes, zst = {zst_size} bytes) + hashed static assets in {}",
        static_dir.display()
    );
    ExitCode::SUCCESS
}
