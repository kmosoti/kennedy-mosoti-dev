#![forbid(unsafe_code)]

mod deploy;
mod deploy_remote;
mod deploy_script;
mod verify;
mod wasm;

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify") => verify::cmd_verify(&args[1..]),
        Some("build-wasm") => wasm::cmd_build_wasm(),
        Some("sign-resume") => cmd_sign_resume(&args[1..]),
        Some("deploy") => deploy::cmd_deploy(&args[1..]),
        _ => {
            eprintln!("usage: cargo run -p xtask -- <verify|build-wasm|sign-resume|deploy>");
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

pub(crate) fn short_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest[..4].iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn sha256_prefix(bytes: &[u8], hex_len: usize) -> String {
    let digest = Sha256::digest(bytes);
    let full: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    full[..hex_len.min(full.len())].to_owned()
}

pub(crate) fn find_tool(name: &str, cache_rel: &str) -> Option<PathBuf> {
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

pub(crate) fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has workspace parent")
        .to_path_buf()
}

pub(crate) fn collect_named_files(dir: &Path, name: &str, out: &mut Vec<PathBuf>) {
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

pub(crate) fn collect_ext_files(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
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
