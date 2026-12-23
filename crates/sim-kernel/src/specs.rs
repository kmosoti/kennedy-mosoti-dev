use alloc::format;
use alloc::string::String;
use alloc::vec;
use graph_ir::{
    GraphEdge, GraphNode, LayerBand, MatrixCell, NodeShape, PipelineStep, Tone, VisualSpec,
};

use crate::{MoiricRepo, SimState};

pub fn pipe_spec(st: &SimState) -> VisualSpec {
    let blocked = !st.drain && st.pipe_fill >= 0.99;
    let pipe_tone = if blocked {
        Tone::Bad
    } else if st.drain {
        Tone::Accent
    } else {
        Tone::Studio
    };
    let title = if st.drain {
        String::from("Messages are being read, so the job can finish.")
    } else if blocked {
        String::from("Full. Both programs are now waiting for each other, very politely, forever.")
    } else {
        String::from("The job is running, but nobody is reading its messages.")
    };
    VisualSpec::Pipeline {
        id: String::from("pipe-deadlock"),
        title,
        conduit_tone: pipe_tone,
        steps: vec![
            PipelineStep {
                id: String::from("child"),
                label: String::from("Rebuild job"),
                sub: String::from(if blocked { "stuck" } else { "sending messages" }),
                tone: if blocked { Tone::Bad } else { Tone::Accent },
                meter: None,
                pulse: false,
            },
            PipelineStep {
                id: String::from("buffer"),
                label: String::from("Waiting messages"),
                sub: format!("{}% full", (st.pipe_fill * 100.0) as u32),
                tone: pipe_tone,
                meter: Some(st.pipe_fill),
                pulse: false,
            },
            PipelineStep {
                id: String::from("supervisor"),
                label: String::from("Controller"),
                sub: String::from(if st.drain {
                    "reading them"
                } else {
                    "not reading them"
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

pub fn repo_spec(st: &SimState) -> VisualSpec {
    match st.repo {
        MoiricRepo::HexCore => VisualSpec::Composite {
            id: String::from("hexcore-composite"),
            items: vec![
                VisualSpec::Layers {
                    id: String::from("hexcore-zones"),
                    title: format!("What the assistant has been told, turn {}", st.hx_turn),
                    bands: vec![
                        LayerBand {
                            id: String::from("z1"),
                            label: String::from("Fixed rules"),
                            sub: String::from("never change"),
                            tone: Tone::Accent,
                            weight: 1.0,
                        },
                        LayerBand {
                            id: String::from("z2"),
                            label: String::from("Earlier work"),
                            sub: format!("{} bytes reused", st.hx_cached_bytes),
                            tone: Tone::Accent,
                            weight: 1.5,
                        },
                        LayerBand {
                            id: String::from("z3"),
                            label: String::from("This turn"),
                            sub: String::from("still a draft"),
                            tone: Tone::Studio,
                            weight: 1.0,
                        },
                    ],
                },
                VisualSpec::Pipeline {
                    id: String::from("hexcore-flow"),
                    title: String::from(
                        "A fix only counts if a test fails before it and passes after it",
                    ),
                    conduit_tone: Tone::Accent,
                    steps: vec![
                        PipelineStep {
                            id: String::from("model"),
                            label: String::from("AI assistant"),
                            sub: String::from("suggests a fix"),
                            tone: Tone::Studio,
                            meter: None,
                            pulse: false,
                        },
                        PipelineStep {
                            id: String::from("kernel"),
                            label: String::from("HexCore"),
                            sub: String::from("checks the rules"),
                            tone: Tone::Accent,
                            meter: None,
                            pulse: false,
                        },
                        PipelineStep {
                            id: String::from("bb"),
                            label: String::from("Known facts"),
                            sub: if st.hx_facts_valid {
                                format!("for code {}", st.hx_digest)
                            } else {
                                String::from("out of date")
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
                            label: String::from("Proof"),
                            sub: String::from(match st.hx_warrant.as_str() {
                                "verified" => "test passed",
                                "invalidated" => "needs redoing",
                                _ => "not yet",
                            }),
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
                    match st.ml_approval.as_str() {
                        "pending" => "wants approval",
                        "approved" => "approved",
                        _ => "working",
                    },
                    if st.ml_approval == "pending" {
                        Tone::Studio
                    } else {
                        Tone::Accent
                    },
                ),
                gnode("bridge", 1, "Milieu", "passes it on", Tone::Studio),
                gnode("tui", 2, "Terminal app", "review here", Tone::Accent),
                gnode("gw", 2, "Web page", "or here", Tone::Accent),
                gnode(
                    "vcr",
                    2,
                    "Recording",
                    if st.ml_vcr_playing {
                        "playing back"
                    } else {
                        "saved session"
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
                "HexCore makes the rules. Milieu shows a person what is happening.",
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
                        label: format!("{}", i + 1),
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
                    String::from("look"),
                    String::from("plan"),
                    String::from("fix"),
                    String::from("check"),
                ],
                active_phase,
                cells,
                caption: String::from(
                    "24 settings on one server. Green is correct, blue has changed, a ring means it was checked.",
                ),
            }
        }
        MoiricRepo::FabricO11y => VisualSpec::Graph {
            id: String::from("fabric-custody"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode("h1", 0, "Server 1", "logs", Tone::Accent),
                gnode("h2", 0, "Server 2", "timings", Tone::Accent),
                gnode("h3", 0, "Server 3", "memory use", Tone::Accent),
                gnode("h4", 0, "Server 4", "job results", Tone::Accent),
                GraphNode {
                    id: String::from("spindle"),
                    layer: 1,
                    label: String::from("Local store"),
                    sub: format!("{} of 40 waiting", st.fb_queue as u32),
                    tone: Tone::Studio,
                    shape: NodeShape::Box,
                    meter: Some(st.fb_queue / 40.0),
                    hidden: false,
                },
                gnode("server", 2, "Main store", "keep and search", Tone::Accent),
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
                        "cut off"
                    } else {
                        "connected"
                    }),
                ),
            ],
            footer: String::from(if st.fb_link_cut {
                "The connection is down. Records wait in the local store."
            } else {
                "Records are sent on as soon as they arrive."
            }),
        },
        MoiricRepo::Realms => VisualSpec::Graph {
            id: String::from("realms-monographs"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode("e1", 0, "Evidence 1", "locked", Tone::Accent),
                gnode("e2", 0, "Evidence 2", "locked", Tone::Accent),
                gnode("e3", 0, "Evidence 3", "locked", Tone::Accent),
                gnode(
                    "gate",
                    1,
                    "Checker",
                    "needs a source",
                    if st.rm_rejected > 0 {
                        Tone::Bad
                    } else {
                        Tone::Studio
                    },
                ),
                gnode(
                    "mA",
                    2,
                    "Document A",
                    &format!("v{}, {} claims", st.rm_edition_a, st.rm_claims_a),
                    Tone::Accent,
                ),
                gnode(
                    "mB",
                    2,
                    "Document B",
                    &format!("v{}, {} claims", st.rm_edition_b, st.rm_claims_b),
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
            footer: format!(
                "Both documents share the same evidence. Claims rejected: {}",
                st.rm_rejected
            ),
        },
        MoiricRepo::Hephaestus => VisualSpec::Graph {
            id: String::from("hephaestus-storage"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                gnode(
                    "jj",
                    0,
                    "Code change",
                    &format!("id {}", st.hp_commit_hash),
                    Tone::Accent,
                ),
                gnode(
                    "wal",
                    1,
                    "Index",
                    &format!("repeats skipped: {}", st.hp_deduped),
                    Tone::Studio,
                ),
                gnode(
                    "cas",
                    2,
                    "Storage",
                    &format!("{} bundles", st.hp_bundles),
                    Tone::Accent,
                ),
                gnode(
                    "mmr",
                    2,
                    "Check log",
                    &format!("{} checks", st.hp_observations),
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
                    Some("split up"),
                ),
                gedge("wal", "cas", Tone::Accent, false, true, false, None),
                gedge("wal", "mmr", Tone::Neutral, false, true, false, None),
            ],
            footer: format!(
                "Change {} keeps the same id however many checks are added",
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
