use std::path::Path;

use nomos_canon::artifact::{Profile, encode};
use nomos_canon::model::{Canon, CanonBuilder, RelationKind};
use nomos_core::condition::{
    Activity, Content, DirectoryCondition, Enablement, FileCondition, Metadata, UnitCondition,
};
use nomos_core::resource::{AccountName, Digest, Mode};

const ROBOTS_TXT: &[u8] = b"User-agent: *\nDisallow: /resume\nDisallow: /api/\n";

fn digest(bytes: &[u8]) -> Digest {
    Digest::from_bytes(nomos_canon::sha256::digest(bytes))
}

fn owned(owner: &str, mode: &str) -> Metadata {
    Metadata {
        owner: Some(AccountName::new(owner).expect("valid account name")),
        group: None,
        mode: Some(Mode::from_octal(mode).expect("valid octal mode")),
    }
}

fn edge_canon() -> Canon {
    let active_enabled = UnitCondition {
        activity: Activity::Active,
        enablement: Enablement::Enabled,
    };
    CanonBuilder::new("mosoti-edge")
        .directory(
            "/etc/mosoti-web",
            DirectoryCondition::Present {
                metadata: owned("root", "0750"),
            },
        )
        .file(
            "/etc/mosoti-web/robots.txt",
            FileCondition::Present {
                content: Content::Exactly(digest(ROBOTS_TXT)),
                metadata: owned("root", "0644"),
            },
        )
        .sysctl("net.ipv4.tcp_syncookies", "1")
        .sysctl("net.ipv4.conf.all.rp_filter", "1")
        .sysctl("net.ipv4.ip_forward", "0")
        .sysctl("kernel.kptr_restrict", "2")
        .sysctl("kernel.dmesg_restrict", "1")
        .unit("spindle.service", active_enabled.clone())
        .unit("mosoti-web.service", active_enabled.clone())
        .unit("caddy.service", active_enabled.clone())
        .unit("tailscaled.service", active_enabled.clone())
        .unit("sshd.service", active_enabled)
        .relate(
            "file:/etc/mosoti-web/robots.txt",
            RelationKind::Requires,
            "directory:/etc/mosoti-web",
        )
        .relate(
            "unit:mosoti-web.service",
            RelationKind::After,
            "unit:spindle.service",
        )
        .relate(
            "unit:caddy.service",
            RelationKind::After,
            "unit:mosoti-web.service",
        )
        .build()
        .expect("valid edge Canon")
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "out".into());
    let out = Path::new(&out);
    let bundle = out.join("bundle");
    std::fs::create_dir_all(&bundle).expect("create output dir");
    std::fs::write(out.join("canon.cbor"), encode(&edge_canon(), Profile::Cbor))
        .expect("write canon.cbor");
    let hex: String = digest(ROBOTS_TXT)
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    std::fs::write(bundle.join(hex), ROBOTS_TXT).expect("write robots.txt blob");
}
