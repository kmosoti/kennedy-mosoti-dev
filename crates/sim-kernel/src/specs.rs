use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use graph_ir::{
    Direction, GraphEdge, GraphNode, LayerBand, MatrixCell, NodeShape, PipelineStep, Tone,
    VisualSpec,
};

use crate::{MoiricRepo, SimState};

pub fn pipe_spec(st: &SimState) -> VisualSpec {
    let blocked = !st.drain && st.pipe_fill >= 0.99;
    let kib = (st.pipe_fill * 64.0) as u32;
    let pipe_tone = if blocked {
        Tone::Bad
    } else if st.drain {
        Tone::Accent
    } else {
        Tone::Studio
    };
    let title = if st.drain {
        String::from("drained · bounded I/O · exit 0")
    } else if blocked {
        String::from("child blocked in write() · stall")
    } else {
        format!("unread pipe: {kib} / 64")
    };
    VisualSpec::Pipeline {
        id: String::from("pipe-deadlock"),
        title,
        conduit_tone: pipe_tone,
        steps: vec![
            PipelineStep {
                id: String::from("child"),
                label: String::from("child proc"),
                sub: String::from(if blocked {
                    "blocked in write()"
                } else {
                    "writing stdout"
                }),
                tone: if blocked { Tone::Bad } else { Tone::Accent },
                meter: None,
                pulse: false,
            },
            PipelineStep {
                id: String::from("buffer"),
                label: String::from("kernel pipe"),
                sub: format!("fill {}%", (st.pipe_fill * 100.0) as u32),
                tone: pipe_tone,
                meter: Some(st.pipe_fill),
                pulse: false,
            },
            PipelineStep {
                id: String::from("supervisor"),
                label: String::from("supervisor"),
                sub: String::from(if st.drain {
                    "reading I/O"
                } else {
                    "not reading"
                }),
                tone: if st.drain {
                    Tone::Accent
                } else {
                    Tone::Neutral
                },
                meter: None,
                pulse: false,
            },
        ],
    }
}

pub fn topo_spec(st: &SimState, now_ms: u64) -> VisualSpec {
    let t_ms = now_ms.saturating_sub(st.topo_offset_ms) % 14_000;
    let mut nodes = Vec::with_capacity(20);
    let mut edges = Vec::new();
    for i in 0..4usize {
        let nw = i >= 2;
        nodes.push(GraphNode {
            id: format!("sh{i}"),
            layer: 0,
            label: format!("SH{}", i + 1),
            sub: String::new(),
            tone: if nw { Tone::Accent } else { Tone::Neutral },
            shape: NodeShape::Square,
            meter: None,
            hidden: nw && t_ms < 4_400 + (i as u64 - 2) * 450,
        });
    }
    for i in 0..16usize {
        let nw = i >= 2;
        nodes.push(GraphNode {
            id: format!("ix{i}"),
            layer: 1,
            label: format!("I{}", i + 1),
            sub: String::new(),
            tone: if nw { Tone::Accent } else { Tone::Neutral },
            shape: NodeShape::Circle,
            meter: None,
            hidden: nw && t_ms < 600 + (i as u64 - 2) * 240,
        });
    }
    for si in 0..4usize {
        for ii in 0..16usize {
            if (si + ii).is_multiple_of(3) || (si < 2 && ii < 2) {
                edges.push(GraphEdge {
                    from: format!("sh{si}"),
                    to: format!("ix{ii}"),
                    tone: Tone::Accent,
                    dashed: false,
                    active: true,
                    bidir: false,
                    label: None,
                });
            }
        }
    }
    VisualSpec::Graph {
        id: String::from("splunk-topo"),
        direction_hint: Some(Direction::Down),
        compact: true,
        nodes,
        edges,
        footer: String::from(
            "outline = existing nodes · teal = newly added (+14 indexers, +2 search heads)",
        ),
    }
}

pub fn repo_spec(st: &SimState) -> VisualSpec {
    match st.repo {
        MoiricRepo::HexCore => VisualSpec::Composite {
            id: String::from("hexcore-composite"),
            items: vec![
                VisualSpec::Layers {
                    id: String::from("hexcore-zones"),
                    title: format!("3-zone prefix cache · turn {}", st.hx_turn),
                    bands: vec![
                        LayerBand {
                            id: String::from("z1"),
                            label: String::from("Z1 invariants"),
                            sub: String::from("frozen prefix"),
                            tone: Tone::Accent,
                            weight: 1.0,
                        },
                        LayerBand {
                            id: String::from("z2"),
                            label: String::from("Z2 committed"),
                            sub: format!("{} cached", st.hx_cached_bytes),
                            tone: Tone::Accent,
                            weight: 1.5,
                        },
                        LayerBand {
                            id: String::from("z3"),
                            label: String::from("Z3 draft"),
                            sub: format!("turn {}", st.hx_turn),
                            tone: Tone::Studio,
                            weight: 1.0,
                        },
                    ],
                },
                VisualSpec::Pipeline {
                    id: String::from("hexcore-flow"),
                    title: String::from(
                        "pre-image exit != 0 -> patched exit == 0 required to verify",
                    ),
                    conduit_tone: Tone::Accent,
                    steps: vec![
                        PipelineStep {
                            id: String::from("model"),
                            label: String::from("Model"),
                            sub: String::from("proposes"),
                            tone: Tone::Studio,
                            meter: None,
                            pulse: false,
                        },
                        PipelineStep {
                            id: String::from("kernel"),
                            label: String::from("Kernel"),
                            sub: String::from("no_std"),
                            tone: Tone::Accent,
                            meter: None,
                            pulse: false,
                        },
                        PipelineStep {
                            id: String::from("bb"),
                            label: String::from("Blackboard"),
                            sub: if st.hx_facts_valid {
                                format!("digest {}", st.hx_digest)
                            } else {
                                String::from("invalidated")
                            },
                            tone: if st.hx_facts_valid {
                                Tone::Accent
                            } else {
                                Tone::Studio
                            },
                            meter: None,
                            pulse: false,
                        },
                        PipelineStep {
                            id: String::from("warrant"),
                            label: String::from("Warrant"),
                            sub: st.hx_warrant.clone(),
                            tone: match st.hx_warrant.as_str() {
                                "verified" => Tone::Accent,
                                "invalidated" => Tone::Bad,
                                _ => Tone::Neutral,
                            },
                            meter: None,
                            pulse: st.hx_warrant == "verified",
                        },
                    ],
                },
            ],
        },
        MoiricRepo::Milieu => VisualSpec::Graph {
            id: String::from("milieu-topology"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode(
                    "daemon",
                    0,
                    "HexCore",
                    &st.ml_approval,
                    if st.ml_approval == "pending" {
                        Tone::Studio
                    } else {
                        Tone::Accent
                    },
                ),
                gnode("bridge", 1, "milieu-bridge", "UDS protocol", Tone::Studio),
                gnode("tui", 2, "milieu-tui", "Ratatui", Tone::Accent),
                gnode("gw", 2, "gateway", "HTTP + SSE", Tone::Accent),
                gnode(
                    "vcr",
                    2,
                    "MILIEU_VCR",
                    if st.ml_vcr_playing {
                        "replaying"
                    } else {
                        "cassette"
                    },
                    if st.ml_vcr_playing {
                        Tone::Studio
                    } else {
                        Tone::Neutral
                    },
                ),
            ],
            edges: vec![
                gedge(
                    "daemon",
                    "bridge",
                    if st.ml_approval == "pending" {
                        Tone::Studio
                    } else {
                        Tone::Accent
                    },
                    false,
                    true,
                    false,
                    None,
                ),
                gedge("bridge", "tui", Tone::Accent, false, true, false, None),
                gedge("bridge", "gw", Tone::Accent, false, true, false, None),
                gedge(
                    "bridge",
                    "vcr",
                    if st.ml_vcr_playing {
                        Tone::Studio
                    } else {
                        Tone::Neutral
                    },
                    false,
                    st.ml_vcr_playing,
                    false,
                    None,
                ),
            ],
            footer: String::from(
                "HexCore owns policy and approvals; Milieu projects typed protocol streams",
            ),
        },
        MoiricRepo::Nomos => {
            let t = st.nm_time_ms;
            let active_phase = if t < 2_500 {
                Some(0)
            } else if t < 3_500 {
                Some(1)
            } else if t < 5_000 {
                Some(2)
            } else if t < 6_500 {
                Some(3)
            } else {
                None
            };
            let cells = (0..24u8)
                .map(|i| {
                    let drifted = st.nm_drift.contains(&i);
                    MatrixCell {
                        id: format!("u{i}"),
                        label: format!("u{i:02}"),
                        tone: if drifted { Tone::Studio } else { Tone::Accent },
                        jitter: drifted,
                        ray: drifted && (2_500..3_500).contains(&t),
                        ring: !st.nm_trace_only && (5_000..6_500).contains(&t),
                    }
                })
                .collect();
            VisualSpec::Matrix {
                id: String::from("nomos-matrix"),
                phases: vec![
                    String::from("observe"),
                    String::from("plan"),
                    String::from("enforce"),
                    String::from("verify"),
                ],
                active_phase,
                cells,
                caption: String::from("desired state: 24 units · amber = drift · ring = verified"),
            }
        }
        MoiricRepo::FabricO11y => VisualSpec::Graph {
            id: String::from("fabric-custody"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode("h1", 0, "host-1", "logs/metrics", Tone::Accent),
                gnode("h2", 0, "host-2", "traces", Tone::Accent),
                gnode("h3", 0, "host-3", "cgroup v2", Tone::Accent),
                gnode("h4", 0, "host-4", "receipts", Tone::Accent),
                GraphNode {
                    id: String::from("spindle"),
                    layer: 1,
                    label: String::from("Spindle WAL"),
                    sub: format!("{} / 40 segs", st.fb_queue as u32),
                    tone: Tone::Studio,
                    shape: NodeShape::Box,
                    meter: Some(st.fb_queue / 40.0),
                    hidden: false,
                },
                gnode("server", 2, "Fabric Server", "retain / query", Tone::Accent),
            ],
            edges: vec![
                gedge("h1", "spindle", Tone::Accent, false, true, false, None),
                gedge("h2", "spindle", Tone::Studio, false, true, false, None),
                gedge("h3", "spindle", Tone::Accent, false, true, false, None),
                gedge("h4", "spindle", Tone::Neutral, false, true, false, None),
                gedge(
                    "spindle",
                    "server",
                    if st.fb_link_cut {
                        Tone::Bad
                    } else {
                        Tone::Accent
                    },
                    st.fb_link_cut,
                    !st.fb_link_cut,
                    !st.fb_link_cut,
                    Some(if st.fb_link_cut {
                        "link down"
                    } else {
                        "SSH ack"
                    }),
                ),
            ],
            footer: String::from(if st.fb_link_cut {
                "link down · buffering durably in Spindle"
            } else {
                "custody ledger isolated per origin · SSH tunnel active"
            }),
        },
        MoiricRepo::Realms => VisualSpec::Graph {
            id: String::from("realms-monographs"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode("e1", 0, "ev-01", "pinned", Tone::Accent),
                gnode("e2", 0, "ev-02", "pinned", Tone::Accent),
                gnode("e3", 0, "ev-03", "pinned", Tone::Accent),
                gnode(
                    "gate",
                    1,
                    "Lean 4 / Z3",
                    "cite invariant",
                    if st.rm_rejected > 0 {
                        Tone::Bad
                    } else {
                        Tone::Studio
                    },
                ),
                gnode(
                    "mA",
                    2,
                    "Monograph A",
                    &format!("v{} · {} claims", st.rm_edition_a, st.rm_claims_a),
                    Tone::Accent,
                ),
                gnode(
                    "mB",
                    2,
                    "Monograph B",
                    &format!("v{} · {} claims", st.rm_edition_b, st.rm_claims_b),
                    Tone::Neutral,
                ),
            ],
            edges: vec![
                gedge("e1", "gate", Tone::Accent, false, true, false, None),
                gedge("e2", "gate", Tone::Accent, false, true, false, None),
                gedge("e3", "gate", Tone::Accent, false, true, false, None),
                gedge("gate", "mA", Tone::Accent, false, true, false, None),
                gedge("gate", "mB", Tone::Neutral, false, true, false, None),
            ],
            footer: format!("shared immutable evidence · rejected={}", st.rm_rejected),
        },
        MoiricRepo::Hephaestus => VisualSpec::Graph {
            id: String::from("hephaestus-storage"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode(
                    "jj",
                    0,
                    "jj-lib",
                    &format!("commit {}", st.hp_commit_hash),
                    Tone::Accent,
                ),
                gnode(
                    "wal",
                    1,
                    "SQLite WAL",
                    &format!("dedup={} · LTX1", st.hp_deduped),
                    Tone::Studio,
                ),
                gnode(
                    "cas",
                    2,
                    "GRNB0002 CAS",
                    &format!("{} bundles", st.hp_bundles),
                    Tone::Accent,
                ),
                gnode(
                    "mmr",
                    2,
                    "MMR Logs",
                    &format!("{} verdicts", st.hp_observations),
                    Tone::Neutral,
                ),
            ],
            edges: vec![
                gedge(
                    "jj",
                    "wal",
                    Tone::Accent,
                    false,
                    true,
                    false,
                    Some("FastCDC"),
                ),
                gedge("wal", "cas", Tone::Accent, false, true, false, None),
                gedge("wal", "mmr", Tone::Neutral, false, true, false, None),
            ],
            footer: format!(
                "commit hash {} unchanged as verdicts append",
                st.hp_commit_hash
            ),
        },
    }
}

fn gnode(id: &str, layer: usize, label: &str, sub: &str, tone: Tone) -> GraphNode {
    GraphNode {
        id: String::from(id),
        layer,
        label: String::from(label),
        sub: String::from(sub),
        tone,
        shape: NodeShape::Box,
        meter: None,
        hidden: false,
    }
}

fn gedge(
    from: &str,
    to: &str,
    tone: Tone,
    dashed: bool,
    active: bool,
    bidir: bool,
    label: Option<&str>,
) -> GraphEdge {
    GraphEdge {
        from: String::from(from),
        to: String::from(to),
        tone,
        dashed,
        active,
        bidir,
        label: label.map(String::from),
    }
}
