use crate::{collect_ext_files, collect_named_files, find_tool, workspace_root};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub(crate) fn cmd_verify(args: &[String]) -> ExitCode {
    let mut require_deny = env::var_os("CI").is_some() || env::var_os("GITHUB_ACTIONS").is_some();
    for arg in args {
        match arg.as_str() {
            "--require-cargo-deny" => require_deny = true,
            other => {
                eprintln!("unknown flag for verify: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    let root = workspace_root();
    let mut errors = Vec::new();
    check_layers(&root, &mut errors);
    check_no_brotli(&root, &mut errors);
    check_no_handwritten_js(&root, &mut errors);
    check_caddyfile(&root, &mut errors);
    check_workflow_pins(&root, &mut errors);
    check_privacy(&root, &mut errors);
    check_cargo_deny(&root, require_deny, &mut errors);

    if errors.is_empty() {
        println!(
            "xtask verify: OK (layers, no-brotli, no-handwritten-js, caddyfile, workflow-pins, privacy, advisories)"
        );
        ExitCode::SUCCESS
    } else {
        for err in &errors {
            eprintln!("xtask FAIL: {err}");
        }
        ExitCode::FAILURE
    }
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

fn check_workflow_pins(root: &Path, errors: &mut Vec<String>) {
    let wf_dir = root.join(".github/workflows");
    if !wf_dir.is_dir() {
        errors.push("missing .github/workflows directory".into());
        return;
    }
    for required in ["workspace-checks.yml", "release-artifacts.yml"] {
        if !wf_dir.join(required).is_file() {
            errors.push(format!(
                "missing required workflow .github/workflows/{required}"
            ));
        }
    }
    if wf_dir.join("ci.yml").exists() {
        errors.push(
            "legacy .github/workflows/ci.yml must stay removed (use workspace-checks.yml)".into(),
        );
    }

    let mut files = Vec::new();
    collect_ext_files(&wf_dir, &["yml", "yaml"], &mut files);
    files.sort();
    for file in files {
        let Ok(txt) = fs::read_to_string(&file) else {
            errors.push(format!("failed to read workflow {}", file.display()));
            continue;
        };
        check_workflow_uses(&file, &txt, errors);
    }
}

fn check_workflow_uses(file: &Path, txt: &str, errors: &mut Vec<String>) {
    for (idx, line) in txt.lines().enumerate() {
        let trimmed = line.trim();
        let trimmed = trimmed.strip_prefix("- ").unwrap_or(trimmed).trim();
        let Some(rest) = trimmed.strip_prefix("uses:") else {
            continue;
        };
        let target = rest
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .trim_matches('\'');
        if !is_pinned_action_ref(target) {
            errors.push(format!(
                "unpinned GitHub Action in {}:{} -> '{target}' (must be local './' or @<40-hex-sha>)",
                file.display(),
                idx + 1
            ));
        }
    }
}

fn is_pinned_action_ref(target: &str) -> bool {
    if target.starts_with("./") {
        return true;
    }
    let Some((action, sha)) = target.split_once('@') else {
        return false;
    };
    !action.is_empty()
        && action.contains('/')
        && sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn check_cargo_deny(root: &Path, require_deny: bool, errors: &mut Vec<String>) {
    let Some(deny_bin) = find_tool("cargo-deny", ".local/bin/cargo-deny") else {
        if require_deny {
            errors.push(
                "cargo-deny binary not found (required when --require-cargo-deny or CI is set)"
                    .into(),
            );
        } else {
            eprintln!("xtask note: cargo-deny not installed; skipping advisory/ban scan");
        }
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
    let mut files: Vec<PathBuf> = vec![
        root.join("README.md"),
        root.join("AGENTS.md"),
        root.join("CONTRIBUTING.md"),
        root.join("SECURITY.md"),
        root.join("flake.nix"),
        root.join("flake.lock"),
    ];
    collect_ext_files(
        &root.join(".github/workflows"),
        &["yml", "yaml"],
        &mut files,
    );
    for dir in ["crates", "adapters", "deploy", "nix", "xtask"] {
        collect_ext_files(
            &root.join(dir),
            &["rs", "css", "toml", "md", "nix", "sh"],
            &mut files,
        );
    }
    let self_file = root.join("xtask/src/verify.rs");
    for file in files {
        if file == self_file {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workflow_pins_accepts_sha_and_local_only() {
        let mut errs = Vec::new();
        let sample = r#"
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  - uses: ./.github/actions/local-step
  - name: bad tag
    uses: dtolnay/rust-toolchain@master
  - uses: Swatinem/rust-cache@v2.9.3
  - uses: actions/cache@3D3C42E5AAC5BA805825DA76410C181273BA90B1
"#;
        check_workflow_uses(Path::new("test.yml"), sample, &mut errs);
        assert_eq!(errs.len(), 3, "unexpected errors: {errs:?}");
        assert!(errs[0].contains("master"));
        assert!(errs[1].contains("v2.9.3"));
        assert!(errs[2].contains("3D3C42E5"));
    }
}
