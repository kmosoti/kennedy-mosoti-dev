use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub(crate) struct SpotInstanceGuard {
    vm_name: String,
    zone: String,
    project: String,
    active: bool,
}

impl SpotInstanceGuard {
    pub(crate) fn arm(vm_name: String, zone: String, project: String) -> Self {
        Self {
            vm_name,
            zone,
            project,
            active: true,
        }
    }

    pub(crate) fn delete_now(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        eprintln!("deleting Spot VM {}...", self.vm_name);
        let _ = Command::new("gcloud")
            .args([
                "compute",
                "instances",
                "delete",
                &self.vm_name,
                "--zone",
                &self.zone,
                "--project",
                &self.project,
                "--quiet",
            ])
            .status();
    }
}

impl Drop for SpotInstanceGuard {
    fn drop(&mut self) {
        self.delete_now();
    }
}

pub(crate) fn run_capture(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {program}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{program} {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

pub(crate) fn run_checked(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("failed to run {program}: {e}"))?;
    if !status.success() {
        return Err(format!("{program} {} exited {status}", args.join(" ")));
    }
    Ok(())
}

pub(crate) fn gcs_exists(uri: &str) -> bool {
    Command::new("gcloud")
        .args(["storage", "ls", uri])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub(crate) fn wait_for_status(
    status_uri: &str,
    vm_name: &str,
    zone: &str,
    project: &str,
    mins: u32,
) -> Result<String, String> {
    let deadline_polls = (mins as usize * 60) / 12 + 5;
    for poll in 1..=deadline_polls {
        if gcs_exists(status_uri) {
            return run_capture("gcloud", &["storage", "cat", status_uri]);
        }
        let state = run_capture(
            "gcloud",
            &[
                "compute",
                "instances",
                "describe",
                vm_name,
                "--zone",
                zone,
                "--project",
                project,
                "--format=value(status)",
            ],
        )
        .unwrap_or_else(|_| String::from("NOT_FOUND"));
        if poll % 5 == 1 {
            println!("waiting for {vm_name} (poll {poll}, state={state})...");
        }
        if matches!(state.as_str(), "NOT_FOUND" | "TERMINATED" | "STOPPED") {
            thread::sleep(Duration::from_secs(5));
            if gcs_exists(status_uri) {
                return run_capture("gcloud", &["storage", "cat", status_uri]);
            }
            return Err(format!(
                "VM {vm_name} ended without status.txt (state={state})"
            ));
        }
        thread::sleep(Duration::from_secs(12));
    }
    Err(format!("timed out waiting for {status_uri}"))
}

pub(crate) fn deploy_to_host(
    ssh: &str,
    toplevel: &str,
    upstream_path: &Path,
    delta_path: &Path,
) -> Result<(), String> {
    let prev_gen = run_capture("ssh", &[ssh, "readlink -f /nix/var/nix/profiles/system"])?;
    println!("rollback anchor: {prev_gen}");

    let upstream = fs::read_to_string(upstream_path).map_err(|e| e.to_string())?;
    let mut missing_check = Command::new("ssh")
        .args([
            ssh,
            "while IFS= read -r p; do [ -z \"$p\" ] || [ -e \"$p\" ] || printf '%s\\n' \"$p\"; done",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ssh upstream check: {e}"))?;
    if let Some(mut stdin) = missing_check.stdin.take() {
        stdin
            .write_all(upstream.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let missing_out = missing_check
        .wait_with_output()
        .map_err(|e| e.to_string())?;
    if !missing_out.status.success() {
        return Err("remote upstream path check failed".into());
    }
    let missing: Vec<&str> = std::str::from_utf8(&missing_out.stdout)
        .map_err(|e| e.to_string())?
        .lines()
        .filter(|l| !l.is_empty())
        .collect();
    if !missing.is_empty() {
        println!(
            "fetching {} missing cache.nixos.org path(s) on {ssh}...",
            missing.len()
        );
        let mut cmd =
            String::from("sudo /run/current-system/sw/bin/nix copy --from https://cache.nixos.org");
        for p in &missing {
            cmd.push(' ');
            cmd.push_str(p);
        }
        run_checked("ssh", &[ssh, &cmd])?;
    }

    println!(
        "streaming {} into {ssh} nix-store --import...",
        delta_path.display()
    );
    let delta_file = File::open(delta_path).map_err(|e| e.to_string())?;
    let mut import_child = Command::new("ssh")
        .args([ssh, "sudo /run/current-system/sw/bin/nix-store --import"])
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("ssh nix-store --import: {e}"))?;
    let mut stdin = import_child.stdin.take().ok_or("missing ssh stdin")?;
    zstd::stream::copy_decode(delta_file, &mut stdin)
        .map_err(|e| format!("zstd decode stream: {e}"))?;
    drop(stdin);
    let import_status = import_child.wait().map_err(|e| e.to_string())?;
    if !import_status.success() {
        return Err(format!("nix-store --import exited {import_status}"));
    }

    let switch_cmd = format!("sudo nomos-cell nix-switch --toplevel '{toplevel}' --action switch");
    run_checked("ssh", &[ssh, &switch_cmd])?;

    if let Err(err) = verify_remote_health(ssh, toplevel) {
        eprintln!("post-switch check failed ({err}); rolling back to {prev_gen}");
        let rb_cmd = format!("sudo nomos-cell nix-switch --toplevel '{prev_gen}' --action switch");
        let _ = run_checked("ssh", &[ssh, &rb_cmd]);
        return Err(err);
    }
    println!("deploy complete: {toplevel}");
    Ok(())
}

fn verify_remote_health(ssh: &str, expected_toplevel: &str) -> Result<(), String> {
    let script = format!(
        r#"set -euo pipefail
for u in mosoti-web.service caddy.service spindle.service; do
  [ "$(systemctl is-active "$u")" = "active" ] || {{ echo "unit $u not active"; exit 1; }}
done
[ "$(curl -sS -o /dev/null -w '%{{http_code}}' http://127.0.0.1:8081/healthz)" = "200" ]
[ "$(curl -sS -o /dev/null -w '%{{http_code}}' http://127.0.0.1:8081/)" = "404" ]
if [ -e /run/nomos-switch-pending ]; then
  sudo systemctl start nomos-deadman-rollback.service
fi
[ ! -e /run/nomos-switch-pending ]
[ "$(readlink -f /nix/var/nix/profiles/system)" = "{expected_toplevel}" ]
canon=$(systemctl cat nomos-cell.service | grep -oE '/nix/store/[^ ]+canon\.cbor' | awk 'NR==1')
trace_out=$(sudo nomos-cell trace --canon "$canon")
echo "$trace_out"
printf '%s\n' "$trace_out" | grep -q '0 variance'
"#
    );
    run_checked("ssh", &[ssh, &script])
}
