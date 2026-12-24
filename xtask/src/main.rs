#![forbid(unsafe_code)]

use flate2::Compression;
use flate2::write::GzEncoder;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify") => cmd_verify(),
        Some("build-wasm") => cmd_build_wasm(),
        Some("sign-resume") => cmd_sign_resume(&args[1..]),
        _ => {
            eprintln!("usage: cargo run -p xtask -- <verify|build-wasm|sign-resume>");
            ExitCode::FAILURE
        }
    }
}

fn cmd_sign_resume(args: &[String]) -> ExitCode {
    let mut key_file: Option<PathBuf> = None;
    let mut ttl_days: u64 = 14;
    let mut base_url = String::from("https://kennedy.mosoti.dev");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--key-file" => {
                i += 1;
                key_file = args.get(i).map(PathBuf::from);
            }
            "--ttl-days" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("--ttl-days requires a number");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<u64>() {
                    Ok(v) if v > 0 && v <= 90 => ttl_days = v,
                    _ => {
                        eprintln!("--ttl-days must be between 1 and 90");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--base-url" => {
                i += 1;
                if let Some(u) = args.get(i) {
                    base_url = u.trim_end_matches('/').to_owned();
                }
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }
    let Some(key_path) = key_file else {
        eprintln!(
            "usage: cargo run -p xtask -- sign-resume --key-file <path> [--ttl-days 14] [--base-url https://kennedy.mosoti.dev]"
        );
        return ExitCode::FAILURE;
    };
    let Ok(mut key) = fs::read(&key_path) else {
        eprintln!("failed to read key file: {}", key_path.display());
        return ExitCode::FAILURE;
    };
    while matches!(key.last(), Some(b'\n' | b'\r')) {
        key.pop();
    }
    if key.is_empty() {
        eprintln!("key file is empty");
        return ExitCode::FAILURE;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let exp = now + ttl_days * 86_400;
    let mut mac = HmacSha256::new_from_slice(&key).expect("HMAC accepts any key length");
    mac.update(format!("resume:v1:{exp}").as_bytes());
    let hex: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    println!("{base_url}/resume?exp={exp}&sig={hex}");
    ExitCode::SUCCESS
}

fn cmd_verify() -> ExitCode {
    let root = workspace_root();
    let mut errors = Vec::new();
    check_layers(&root, &mut errors);
    check_no_brotli(&root, &mut errors);
    check_no_handwritten_js(&root, &mut errors);
    check_caddyfile(&root, &mut errors);
    check_privacy(&root, &mut errors);
    check_cargo_deny(&root, &mut errors);

    if errors.is_empty() {
        println!(
            "xtask verify: OK (layers, no-brotli, no-handwritten-js, caddyfile, privacy, advisories)"
        );
        ExitCode::SUCCESS
    } else {
        for err in &errors {
            eprintln!("xtask FAIL: {err}");
        }
        ExitCode::FAILURE
    }
}

fn short_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest[..4].iter().map(|b| format!("{b:02x}")).collect()
}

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

fn cmd_build_wasm() -> ExitCode {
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
    let font_display_bytes = fs::read(root.join("crates/web-server/assets/unbounded.woff2"))
        .expect("read unbounded.woff2");

    let wasm_name = format!("web_wasm_bg.{}.wasm", short_sha256(&wasm_bytes));
    let js_name = format!("web_wasm.{}.js", short_sha256(&js_bytes));
    let font_name = format!("inconsolata.{}.woff2", short_sha256(&font_bytes));
    let font_sans_name = format!("schibsted-grotesk.{}.woff2", short_sha256(&font_sans_bytes));
    let font_display_name = format!("unbounded.{}.woff2", short_sha256(&font_display_bytes));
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
        (&font_display_name, font_display_bytes.as_slice()),
    ] {
        if let Err(e) = write_precompressed(&static_dir.join(name), bytes) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    }

    let manifest = format!(
        "{{\"init_js\":\"/static/{init_name}\",\"font_woff2\":\"/static/{font_name}\",\"font_sans_woff2\":\"/static/{font_sans_name}\",\"font_display_woff2\":\"/static/{font_display_name}\",\"wasm\":\"/static/{wasm_name}\",\"wasm_js\":\"/static/{js_name}\"}}\n"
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

fn find_tool(name: &str, cache_rel: &str) -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let p = dir.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(home) = env::var("HOME") {
        let p = PathBuf::from(home).join(cache_rel);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has workspace parent")
        .to_path_buf()
}

fn check_layers(root: &Path, errors: &mut Vec<String>) {
    let inner = [
        "crates/graph-ir/Cargo.toml",
        "crates/layout-core/Cargo.toml",
        "crates/sim-kernel/Cargo.toml",
        "crates/web-ports/Cargo.toml",
    ];
    let forbidden = [
        "leptos",
        "axum",
        "tokio",
        "web-sys",
        "wasm-bindgen",
        "brain-fake",
        "web-ui",
        "web-wasm",
        "web-server",
    ];
    for rel in inner {
        let p = root.join(rel);
        let Ok(txt) = fs::read_to_string(&p) else {
            errors.push(format!("missing {rel}"));
            continue;
        };
        for bad in forbidden {
            if txt.contains(bad) {
                errors.push(format!(
                    "layer violation: {rel} references forbidden crate '{bad}'"
                ));
            }
        }
    }
}

fn check_no_brotli(root: &Path, errors: &mut Vec<String>) {
    let mut files = vec![root.join("Cargo.toml"), root.join("Cargo.lock")];
    for dir in ["crates", "adapters"] {
        collect_named_files(&root.join(dir), "Cargo.toml", &mut files);
    }
    for file in files {
        let Ok(txt) = fs::read_to_string(&file) else {
            continue;
        };
        let is_lock = file.file_name().is_some_and(|n| n == "Cargo.lock");
        if is_lock {
            if txt.contains("name = \"brotli\"") || txt.contains("name = \"brotli-decompressor\"") {
                errors.push(format!(
                    "Cargo.lock contains brotli crate: {}",
                    file.display()
                ));
            }
        } else {
            for line in txt.lines() {
                let t = line.trim();
                if !t.starts_with('#') && t.contains("brotli") {
                    errors.push(format!("brotli reference in {}: {t}", file.display()));
                }
            }
        }
    }
}

fn check_no_handwritten_js(root: &Path, errors: &mut Vec<String>) {
    let mut js_files = Vec::new();
    for dir in ["crates", "adapters"] {
        collect_ext_files(&root.join(dir), &["js", "mjs"], &mut js_files);
    }
    for f in js_files {
        errors.push(format!(
            "handwritten JS forbidden (use adapters/web-wasm): {}",
            f.display()
        ));
    }
}

fn check_caddyfile(root: &Path, errors: &mut Vec<String>) {
    let p = root.join("deploy/Caddyfile");
    let Ok(txt) = fs::read_to_string(&p) else {
        errors.push(format!("missing {}", p.display()));
        return;
    };
    if !txt.contains("route {") {
        errors.push("deploy/Caddyfile must wrap directives in explicit `route {`".into());
    }
    for line in txt.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            continue;
        }
        if (t.starts_with("encode ") || t.starts_with("precompressed "))
            && t.split_whitespace().any(|tok| tok == "br")
        {
            errors.push(format!("deploy/Caddyfile enables brotli: {t}"));
        }
    }
}

fn check_cargo_deny(root: &Path, errors: &mut Vec<String>) {
    let Some(deny_bin) = find_tool("cargo-deny", ".local/bin/cargo-deny") else {
        return;
    };
    let status = Command::new(deny_bin)
        .current_dir(root)
        .args(["check", "advisories", "bans"])
        .status();
    if !matches!(status, Ok(s) if s.success()) {
        errors.push("cargo-deny check advisories bans failed".into());
    }
}

fn check_privacy(root: &Path, errors: &mut Vec<String>) {
    let forbidden = [
        "jpmorgan",
        "chase",
        "moiric-canon-vault",
        "claude:search",
        "outlive lock-in",
        "legible under pressure",
        "/home/kmosoti",
        "fd7a:",
        "tail4d5631",
        "142.93.",
        "192.241.177.",
        "100.113.",
        "100.103.",
        "fedora-blade",
    ];
    let mut files = vec![
        root.join("README.md"),
        root.join("AGENTS.md"),
        root.join("flake.nix"),
    ];
    for dir in ["crates", "adapters", "deploy", "nix"] {
        collect_ext_files(
            &root.join(dir),
            &["rs", "toml", "md", "nix", "sh"],
            &mut files,
        );
    }
    for file in files {
        let Ok(txt) = fs::read_to_string(&file) else {
            continue;
        };
        let lower = txt.to_ascii_lowercase();
        for term in forbidden {
            if lower.contains(term) {
                errors.push(format!(
                    "privacy/contract hit '{term}' in {}",
                    file.display()
                ));
            }
        }
    }
}

fn collect_named_files(dir: &Path, name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_named_files(&path, name, out);
        } else if path.file_name().is_some_and(|n| n == name) {
            out.push(path);
        }
    }
}

fn collect_ext_files(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_ext_files(&path, exts, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| exts.contains(&e))
        {
            out.push(path);
        }
    }
}
