#![forbid(unsafe_code)]

use web_ports::{BrainReply, BrainRequest, CharacterBrain, CitationRef, EvidenceClass};

#[derive(Debug, Default, Clone, Copy)]
pub struct FakeBrain;

impl CharacterBrain for FakeBrain {
    fn respond(&self, req: &BrainRequest) -> BrainReply {
        let q = req.question.trim().to_ascii_lowercase();
        if q.is_empty() {
            return BrainReply {
                answer: String::from(
                    "Ask about production Linux/Salt/Splunk work or any public MoiricDev repo (HexCore, Milieu, Nomos, FabricO11y, Realms, Hephaestus).",
                ),
                evidence: EvidenceClass::Independent,
                citations: vec![],
            };
        }
        if q.contains("hexcore") {
            return reply(
                "HexCore is a Sans-I/O hexagonal Rust runtime with a 3-zone prefix cache and OracleWarrantProof gating (pre-image exit != 0, patched exit == 0).",
                EvidenceClass::Independent,
                cite(
                    "repo:hexcore",
                    "MoiricDev/HexCore",
                    "https://github.com/MoiricDev/HexCore",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("milieu") {
            return reply(
                "Milieu connects to a headless HexCore daemon over a Unix domain socket, rendering a Ratatui workbench and loopback SSE gateway with MILIEU_VCR replay.",
                EvidenceClass::Independent,
                cite(
                    "repo:milieu",
                    "MoiricDev/Milieu",
                    "https://github.com/MoiricDev/Milieu",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("nomos") {
            return reply(
                "Nomos reconciles Linux host state against a compiled Canon via native D-Bus, netlink, and systemd interfaces, verifying postconditions after apply.",
                EvidenceClass::Independent,
                cite(
                    "repo:nomos",
                    "MoiricDev/Nomos",
                    "https://github.com/MoiricDev/Nomos",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("fabric") || q.contains("spindle") {
            return reply(
                "FabricO11y separates local Spindle custody logs from canonical query projections so observations survive dropped SSH links.",
                EvidenceClass::Independent,
                cite(
                    "repo:fabrico11y",
                    "MoiricDev/FabricO11y",
                    "https://github.com/MoiricDev/FabricO11y",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("realms") || q.contains("monograph") {
            return reply(
                "Realms composes living Monographs over shared immutable evidence nodes behind Lean 4 and Z3 publication invariants.",
                EvidenceClass::Independent,
                cite(
                    "repo:realms",
                    "MoiricDev/Realms",
                    "https://github.com/MoiricDev/Realms",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("hephaestus") || q.contains("jj") {
            return reply(
                "Hephaestus (v0.1.0-alpha.1) is a Jujutsu (jj-lib) storage backend with FastCDC BLAKE3 CAS bundles, SQLite WAL LTX1 snapshots, and orthogonal MMR audit logs.",
                EvidenceClass::Independent,
                cite(
                    "repo:hephaestus",
                    "MoiricDev/Hephaestus",
                    "https://github.com/MoiricDev/Hephaestus",
                    EvidenceClass::Independent,
                ),
            );
        }
        if q.contains("pipe") || q.contains("deadlock") || q.contains("repave") {
            return reply(
                "Diagnosed and eliminated 90+ minute Python rebuild-supervisor stalls caused by unread subprocess output pipes; hardened orchestration with active draining, bounded I/O, explicit terminal states, and safer retries (failed transactions fell from 18/63 to 4/67 across comparable 30-day windows).",
                EvidenceClass::Production,
                cite(
                    "rec:repave",
                    "Rebuild supervisor RCA record",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        if q.contains("salt")
            || q.contains("forwarder")
            || q.contains("rhel")
            || q.contains("selinux")
        {
            return reply(
                "Refactored composable SaltStack Splunk forwarder configs across a 3,000+ RHEL host fleet with least-privilege systemd controls, staged rollout checks, SELinux fcontext/restorecon labeling, and canary RHEL/DNF patch-posture validation.",
                EvidenceClass::Production,
                cite(
                    "rec:forwarder",
                    "RHEL fleet convergence record",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        if q.contains("splunk")
            || q.contains("scale")
            || q.contains("topology")
            || q.contains("dashboard")
        {
            return reply(
                "Expanded a distributed Splunk Enterprise topology by 14 indexers and 2 search heads, automated search-filter policy updates across 3,000+ Splunk roles in Python, and built a dashboard publishing pipeline enforcing 23 JSON validation rules.",
                EvidenceClass::Production,
                cite(
                    "rec:splunk",
                    "Splunk scale-out & validation record",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        if q.contains("skill")
            || q.contains("certif")
            || q.contains("aws")
            || q.contains("cribl")
            || q.contains("stack")
        {
            return reply(
                "Languages: Python, Bash, SQL, JavaScript, Rust (independent). Infra: SaltStack, RHEL/Linux, systemd, SELinux, DNF, VMware vRA APIs, AWS. Observability: Splunk Enterprise, SPL, HEC, Kafka, Logstash, OpenTelemetry (independent). Certs: AWS SAA, Splunk Admin/Power User/User, Cribl User.",
                EvidenceClass::Production,
                cite(
                    "rec:skills",
                    "Skills & certifications",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        if q.contains("logstash")
            || q.contains("kafka")
            || q.contains("certificate")
            || q.contains("cert-exp")
            || q.contains("watcher")
        {
            return reply(
                "Reconciled Logstash configs against source truth by analyzing 25,234 Logstash/Kafka automation telemetry events, and added scheduled host inventory, watcher state, and certificate-expiry visibility.",
                EvidenceClass::Production,
                cite(
                    "rec:logstash",
                    "Logstash/Kafka reconciliation record",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        if q.contains("experience")
            || q.contains("role")
            || q.contains("netbuilder")
            || q.contains("career")
        {
            return reply(
                "Engineer (Observability & Infrastructure) at NETbuilder (Aug 2024 – Present, Plano, TX; formerly Associate Observability Engineer). Previously DataAnnotation.tech (Jan 2024 – Present), AWS Associate Solutions Architect (2023), NCR Voyix intern (2022), ServiceLink (2019–2022), B.S. Software Engineering UT Arlington (Dec 2022).",
                EvidenceClass::Production,
                cite(
                    "rec:career",
                    "Experience timeline",
                    "https://kennedy.mosoti.dev/",
                    EvidenceClass::Production,
                ),
            );
        }
        BrainReply {
            answer: String::from(
                "I don't have details on that here — try asking about HexCore, Milieu, Nomos, FabricO11y, Realms, Hephaestus, Splunk scale-out, SaltStack/RHEL, Logstash/Kafka, skills, or career.",
            ),
            evidence: EvidenceClass::Independent,
            citations: vec![],
        }
    }
}

fn reply(answer: &str, evidence: EvidenceClass, citation: CitationRef) -> BrainReply {
    BrainReply {
        answer: String::from(answer),
        evidence,
        citations: vec![citation],
    }
}

fn cite(id: &str, title: &str, url: &str, evidence: EvidenceClass) -> CitationRef {
    CitationRef {
        id: String::from(id),
        title: String::from(title),
        url: String::from(url),
        evidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grounds_known_and_rejects_unknown_queries() {
        let brain = FakeBrain;
        let rep = brain.respond(&BrainRequest {
            question: String::from("Tell me about HexCore"),
        });
        assert_eq!(rep.evidence, EvidenceClass::Independent);
        assert_eq!(rep.citations.len(), 1);
        assert_eq!(rep.citations[0].id, "repo:hexcore");

        let prod = brain.respond(&BrainRequest {
            question: String::from("What happened with the pipe deadlock?"),
        });
        assert_eq!(prod.evidence, EvidenceClass::Production);

        let certs = brain.respond(&BrainRequest {
            question: String::from("What are your certifications and skills?"),
        });
        assert_eq!(certs.citations[0].id, "rec:skills");

        let unk = brain.respond(&BrainRequest {
            question: String::from("What is your private client name?"),
        });
        assert!(unk.answer.starts_with("I don't have details"));
        assert!(unk.citations.is_empty());
    }
}
