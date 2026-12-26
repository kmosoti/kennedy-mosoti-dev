use crate::deploy_remote::{
    SpotInstanceGuard, deploy_to_host, gcs_exists, run_capture, run_checked, wait_for_status,
};
use crate::deploy_script::{ScriptParams, render_startup_script};
use crate::{sha256_prefix, workspace_root};
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_PROFILE: &str = "c3d-standard-16-lssd";
const DEFAULT_MINS: u32 = 20;
const DEFAULT_PROJECT: &str = "moiric";
const DEFAULT_ZONE: &str = "us-central1-a";
const DEFAULT_SUBNET: &str = "green-infra-ipv6-only";
const DEFAULT_BUCKET: &str = "moiric-offload-cache";
const DEFAULT_SA: &str = "sa-offload-worker@moiric.iam.gserviceaccount.com";
const DEFAULT_SIGNING_SECRET: &str = "moiric-offload-nix-signing-key";

#[derive(Debug)]
struct DeployArgs {
    host: String,
    ssh: String,
    profile: String,
    mins: u32,
    skip_vm_test: bool,
    build_only: bool,
    dry_run: bool,
    gcp_project: String,
    gcp_zone: String,
    gcp_subnet: String,
    gcs_bucket: String,
    ledger_db: PathBuf,
    scratch_dir: Option<PathBuf>,
}

pub(crate) fn cmd_deploy(raw: &[String]) -> ExitCode {
    let args = match parse_args(raw) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("deploy error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let root = workspace_root();
    if let Err(err) = run_deploy(&root, &args) {
        eprintln!("deploy FAILED: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn parse_args(raw: &[String]) -> Result<DeployArgs, String> {
    let mut host = None;
    let mut ssh = None;
    let mut profile = String::from(DEFAULT_PROFILE);
    let mut mins = DEFAULT_MINS;
    let mut skip_vm_test = false;
    let mut build_only = false;
    let mut dry_run = false;
    let mut gcp_project = String::from(DEFAULT_PROJECT);
    let mut gcp_zone = String::from(DEFAULT_ZONE);
    let mut gcp_subnet = String::from(DEFAULT_SUBNET);
    let mut gcs_bucket = String::from(DEFAULT_BUCKET);
    let mut ledger_db = default_ledger_path()?;
    let mut scratch_dir = None;

    let mut i = 0;
    while i < raw.len() {
        let take = |idx: &mut usize, flag: &str| -> Result<String, String> {
            *idx += 1;
            raw.get(*idx)
                .cloned()
                .ok_or_else(|| format!("{flag} requires a value"))
        };
        match raw[i].as_str() {
            "--host" => host = Some(take(&mut i, "--host")?),
            "--ssh" => ssh = Some(take(&mut i, "--ssh")?),
            "--profile" => profile = take(&mut i, "--profile")?,
            "--mins" => {
                let v = take(&mut i, "--mins")?;
                mins = v
                    .parse::<u32>()
                    .ok()
                    .filter(|m| *m >= 5 && *m <= 60)
                    .ok_or_else(|| format!("--mins must be between 5 and 60 (got {v})"))?;
            }
            "--skip-vm-test" => skip_vm_test = true,
            "--build-only" => build_only = true,
            "--dry-run" => dry_run = true,
            "--gcp-project" => gcp_project = take(&mut i, "--gcp-project")?,
            "--gcp-zone" => gcp_zone = take(&mut i, "--gcp-zone")?,
            "--gcp-subnet" => gcp_subnet = take(&mut i, "--gcp-subnet")?,
            "--gcs-bucket" => gcs_bucket = take(&mut i, "--gcs-bucket")?,
            "--ledger-db" => ledger_db = PathBuf::from(take(&mut i, "--ledger-db")?),
            "--scratch-dir" => scratch_dir = Some(PathBuf::from(take(&mut i, "--scratch-dir")?)),
            other => return Err(format!("unknown flag: {other}")),
        }
        i += 1;
    }

    let host = host.ok_or(
        "usage: xtask deploy --host <name> [--ssh dev@<name>] [--dry-run] [--build-only] [--skip-vm-test]",
    )?;
    let ssh = ssh.unwrap_or_else(|| format!("dev@{host}"));
    Ok(DeployArgs {
        host,
        ssh,
        profile,
        mins,
        skip_vm_test,
        build_only,
        dry_run,
        gcp_project,
        gcp_zone,
        gcp_subnet,
        gcs_bucket,
        ledger_db,
        scratch_dir,
    })
}

fn default_ledger_path() -> Result<PathBuf, String> {
    let home = env::var_os("HOME").ok_or("HOME is not set; pass --ledger-db")?;
    Ok(PathBuf::from(home).join(".local/state/nomos/offload.sqlite3"))
}

fn preflight_workspace(root: &Path, host: &str) -> Result<(), String> {
    if !root.join("flake.lock").is_file() {
        return Err("missing flake.lock".into());
    }
    let host_cfg = root.join(format!("nix/hosts/local/{host}.nix"));
    if !host_cfg.is_file() {
        return Err(format!("missing host config {}", host_cfg.display()));
    }
    for dirty in ["target", "dist"] {
        if root.join(dirty).exists() {
            return Err(format!(
                "remove {dirty}/ from repo root before deploying so path:. stays clean (set CARGO_TARGET_DIR outside the repo)"
            ));
        }
    }
    Ok(())
}

fn run_deploy(root: &Path, args: &DeployArgs) -> Result<(), String> {
    preflight_workspace(root, &args.host)?;
    let flake_ref = format!("path:{}", root.display());
    let attr = format!(
        "{flake_ref}#nixosConfigurations.{}.config.system.build.toplevel",
        args.host
    );
    let drv_path = run_capture("nix", &["path-info", "--derivation", &attr])?;
    let drv_base = Path::new(&drv_path)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("invalid derivation path")?;

    let archive_raw = run_capture(
        "nix",
        &["flake", "archive", "--dry-run", "--json", &flake_ref],
    )?;
    let archive: Value =
        serde_json::from_str(&archive_raw).map_err(|e| format!("parse flake archive JSON: {e}"))?;
    let src_self = archive["path"].as_str().ok_or("missing archive.path")?;
    let src_nomos = archive["inputs"]["nomos"]["path"]
        .as_str()
        .ok_or("missing archive.inputs.nomos.path")?;
    let src_fabric = archive["inputs"]["fabrico11y"]["path"]
        .as_str()
        .ok_or("missing archive.inputs.fabrico11y.path")?;
    let src_nixpkgs = archive["inputs"]["nomos"]["inputs"]["nixpkgs"]["path"]
        .as_str()
        .ok_or("missing archive.inputs.nomos.inputs.nixpkgs.path")?;

    let base_key = sha256_prefix(
        format!("{src_nomos}\n{src_fabric}\n{src_nixpkgs}").as_bytes(),
        16,
    );
    let mut prebuilt_input = fs::read(root.join("Cargo.lock")).map_err(|e| e.to_string())?;
    prebuilt_input
        .extend_from_slice(&fs::read(root.join("flake.lock")).map_err(|e| e.to_string())?);
    let prebuilt_key = sha256_prefix(&prebuilt_input, 16);

    let ledger = args.ledger_db.display().to_string();
    let budget_raw = run_capture("nomos-ctl", &["budget", "--db", &ledger])?;
    let budget: Value =
        serde_json::from_str(&budget_raw).map_err(|e| format!("budget JSON: {e}"))?;
    let suspect = budget["suspect_unreaped_count"].as_u64().unwrap_or(1);
    if suspect > 0 {
        return Err(format!(
            "nomos-ctl reports suspect_unreaped_count={suspect}; aborting"
        ));
    }

    let base_uri = format!(
        "gs://{}/staging/mosoti-shared/base-sources-{base_key}.tar",
        args.gcs_bucket
    );
    let prebuilt_uri = format!(
        "gs://{}/staging/mosoti-shared/prebuilt-{prebuilt_key}.tar",
        args.gcs_bucket
    );
    let base_hit = gcs_exists(&base_uri);
    let prebuilt_hit = gcs_exists(&prebuilt_uri);

    println!("host: {}", args.host);
    println!("toplevel_drv: {drv_base}");
    println!("base_sources_cache: {base_uri} (hit={base_hit})");
    println!("prebuilt_cache: {prebuilt_uri} (hit={prebuilt_hit})");
    println!("budget: {budget_raw}");

    if args.dry_run {
        println!("dry-run complete; no lease admitted and no VM launched");
        return Ok(());
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let short_self = sha256_prefix(src_self.as_bytes(), 8);
    let job_id = format!("mosoti-{short_self}-{now}");
    let vm_name = format!("offload-{job_id}");
    let stage_prefix = format!("gs://{}/staging/{job_id}", args.gcs_bucket);

    let mins_s = args.mins.to_string();
    let admit_raw = run_capture(
        "nomos-ctl",
        &[
            "burst",
            "build-closure",
            "--drv",
            drv_base,
            "--profile",
            &args.profile,
            "--mins",
            &mins_s,
            "--job-id",
            &job_id,
            "--db",
            &ledger,
        ],
    )?;
    println!("admission: {admit_raw}");
    let admit: Value =
        serde_json::from_str(&admit_raw).map_err(|e| format!("admission JSON: {e}"))?;
    if admit["decision"].as_str() != Some("admit") {
        return Err(format!("lease refused: {admit_raw}"));
    }

    let work = args
        .scratch_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("/data/tmp/{job_id}")));
    fs::create_dir_all(&work).map_err(|e| format!("mkdir {}: {e}", work.display()))?;

    if !base_hit {
        println!("staging base sources ({base_key})...");
        let base_dir = work.join("base-src");
        let base_tar = work.join("base-sources.tar");
        run_checked(
            "nix",
            &[
                "copy",
                "--no-check-sigs",
                "--to",
                &format!("file://{}?compression=zstd", base_dir.display()),
                src_nomos,
                src_fabric,
                src_nixpkgs,
            ],
        )?;
        run_checked(
            "tar",
            &[
                "-C",
                &base_dir.display().to_string(),
                "-cf",
                &base_tar.display().to_string(),
                ".",
            ],
        )?;
        run_checked(
            "gcloud",
            &["storage", "cp", &base_tar.display().to_string(), &base_uri],
        )?;
    }

    println!("staging self source ({short_self})...");
    let self_dir = work.join("self-src");
    let self_tar = work.join("self-src.tar");
    run_checked(
        "nix",
        &[
            "copy",
            "--no-check-sigs",
            "--to",
            &format!("file://{}?compression=zstd", self_dir.display()),
            src_self,
        ],
    )?;
    run_checked(
        "tar",
        &[
            "-C",
            &self_dir.display().to_string(),
            "-cf",
            &self_tar.display().to_string(),
            ".",
        ],
    )?;
    run_checked(
        "gcloud",
        &[
            "storage",
            "cp",
            &self_tar.display().to_string(),
            &format!("{stage_prefix}/self-src.tar"),
        ],
    )?;

    let script = render_startup_script(&ScriptParams {
        host: &args.host,
        vm_name: &vm_name,
        gcp_project: &args.gcp_project,
        bucket: &args.gcs_bucket,
        job_id: &job_id,
        base_key: &base_key,
        prebuilt_key: &prebuilt_key,
        signing_secret: DEFAULT_SIGNING_SECRET,
        src_self,
        src_nomos,
        src_fabric,
        src_nixpkgs,
        skip_vm_test: args.skip_vm_test,
    });
    let script_path = work.join("startup.sh");
    fs::write(&script_path, script).map_err(|e| format!("write startup.sh: {e}"))?;

    let mut guard = SpotInstanceGuard::arm(
        vm_name.clone(),
        args.gcp_zone.clone(),
        args.gcp_project.clone(),
    );
    let max_run = format!("--max-run-duration={}s", args.mins * 60);
    let nic = format!(
        "subnet={},stack-type=IPV6_ONLY,ipv6-network-tier=PREMIUM,nic-type=GVNIC",
        args.gcp_subnet
    );
    let meta = format!("startup-script={}", script_path.display());
    run_checked(
        "gcloud",
        &[
            "compute",
            "instances",
            "create",
            &vm_name,
            "--project",
            &args.gcp_project,
            "--zone",
            &args.gcp_zone,
            "--machine-type",
            &args.profile,
            "--image-family=ubuntu-2204-lts",
            "--image-project=ubuntu-os-cloud",
            "--boot-disk-size=50GB",
            "--boot-disk-type=hyperdisk-balanced",
            "--network-interface",
            &nic,
            "--service-account",
            DEFAULT_SA,
            "--scopes=cloud-platform",
            "--provisioning-model=SPOT",
            "--instance-termination-action=DELETE",
            &max_run,
            "--no-restart-on-failure",
            "--maintenance-policy=TERMINATE",
            "--metadata-from-file",
            &meta,
        ],
    )?;

    let status_uri = format!("{stage_prefix}/status.txt");
    let final_status = wait_for_status(
        &status_uri,
        &vm_name,
        &args.gcp_zone,
        &args.gcp_project,
        args.mins,
    )?;
    guard.delete_now();

    let log_path = work.join("build.log");
    let _ = run_checked(
        "gcloud",
        &[
            "storage",
            "cp",
            &format!("{stage_prefix}/build.log"),
            &log_path.display().to_string(),
        ],
    );
    if final_status != "DONE" {
        return Err(format!(
            "Spot build ended with status '{final_status}'; see {}",
            log_path.display()
        ));
    }

    let outputs_path = work.join("outputs.json");
    let upstream_path = work.join("upstream-paths.txt");
    let delta_path = work.join("delta.nar.zst");
    for (name, dst) in [
        ("outputs.json", &outputs_path),
        ("upstream-paths.txt", &upstream_path),
        ("delta.nar.zst", &delta_path),
    ] {
        run_checked(
            "gcloud",
            &[
                "storage",
                "cp",
                &format!("{stage_prefix}/{name}"),
                &dst.display().to_string(),
            ],
        )?;
    }
    let _ = run_checked("gcloud", &["storage", "rm", "-r", &stage_prefix]);

    let outputs: Value =
        serde_json::from_str(&fs::read_to_string(&outputs_path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("parse outputs.json: {e}"))?;
    let toplevel = outputs["toplevel"]
        .as_str()
        .ok_or("missing outputs.toplevel")?;
    println!("build outputs: {outputs}");

    if args.build_only {
        println!("--build-only set; artifacts saved in {}", work.display());
        return Ok(());
    }

    deploy_to_host(&args.ssh, toplevel, &upstream_path, &delta_path)?;
    let _ = fs::remove_dir_all(&work);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_requires_host_and_bounds_mins() {
        assert!(parse_args(&[]).is_err());
        assert!(
            parse_args(&["--host".into(), "edge".into(), "--mins".into(), "2".into()]).is_err()
        );
        let ok = parse_args(&["--host".into(), "edge".into(), "--dry-run".into()]).unwrap();
        assert_eq!(ok.host, "edge");
        assert_eq!(ok.ssh, "dev@edge");
        assert!(ok.dry_run);
        assert_eq!(ok.mins, DEFAULT_MINS);
    }

    #[test]
    fn startup_script_has_no_pipefail_head_hazard_and_checks_five_keys() {
        let script = render_startup_script(&ScriptParams {
            host: "edge-example",
            vm_name: "offload-test",
            gcp_project: "proj",
            bucket: "bkt",
            job_id: "job-1",
            base_key: "abc",
            prebuilt_key: "def",
            signing_secret: "sec",
            src_self: "/nix/store/self",
            src_nomos: "/nix/store/nomos",
            src_fabric: "/nix/store/fabric",
            src_nixpkgs: "/nix/store/nixpkgs",
            skip_vm_test: false,
        });
        assert!(!script.contains("| head"));
        assert!(script.contains("NIX_INSTALLER_NO_CHANNEL_ADD=1"));
        assert!(script.contains("font_display_woff2"));
        assert!(script.contains("nix-store --export"));
        assert!(script.contains("delta.nar.zst"));
    }
}
