#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Accent,
    Studio,
    Bad,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeShape {
    Box,
    Square,
    Circle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Right,
    Down,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerBand {
    pub id: String,
    pub label: String,
    pub sub: String,
    pub tone: Tone,
    pub weight: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineStep {
    pub id: String,
    pub label: String,
    pub sub: String,
    pub tone: Tone,
    pub meter: Option<f32>,
    pub pulse: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixCell {
    pub id: String,
    pub label: String,
    pub tone: Tone,
    pub jitter: bool,
    pub ray: bool,
    pub ring: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub layer: usize,
    pub label: String,
    pub sub: String,
    pub tone: Tone,
    pub shape: NodeShape,
    pub meter: Option<f32>,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub tone: Tone,
    pub dashed: bool,
    pub active: bool,
    pub bidir: bool,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum VisualSpec {
    Layers {
        id: String,
        title: String,
        bands: Vec<LayerBand>,
    },
    Pipeline {
        id: String,
        title: String,
        conduit_tone: Tone,
        steps: Vec<PipelineStep>,
    },
    Matrix {
        id: String,
        phases: Vec<String>,
        active_phase: Option<usize>,
        cells: Vec<MatrixCell>,
        caption: String,
    },
    Composite {
        id: String,
        items: Vec<VisualSpec>,
    },
    Graph {
        id: String,
        direction_hint: Option<Direction>,
        compact: bool,
        nodes: Vec<GraphNode>,
        edges: Vec<GraphEdge>,
        footer: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyCollection(String),
    DuplicateId(String),
    DanglingEdgeEndpoint { edge: String, missing: String },
    CycleDetected { spec_id: String },
}

pub fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for &b in bytes {
        h ^= u32::from(b);
        h = h.wrapping_mul(16_777_619);
    }
    h
}

pub fn validate(spec: &VisualSpec) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();
    validate_into(spec, &mut errors);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn validate_into(spec: &VisualSpec, errors: &mut Vec<ValidationError>) {
    match spec {
        VisualSpec::Layers { id, bands, .. } => {
            if bands.is_empty() {
                errors.push(ValidationError::EmptyCollection(format!("{id}.bands")));
            }
            check_unique(bands.iter().map(|b| b.id.as_str()), errors);
        }
        VisualSpec::Pipeline { id, steps, .. } => {
            if steps.is_empty() {
                errors.push(ValidationError::EmptyCollection(format!("{id}.steps")));
            }
            check_unique(steps.iter().map(|s| s.id.as_str()), errors);
        }
        VisualSpec::Matrix { id, cells, .. } => {
            if cells.is_empty() {
                errors.push(ValidationError::EmptyCollection(format!("{id}.cells")));
            }
            check_unique(cells.iter().map(|c| c.id.as_str()), errors);
        }
        VisualSpec::Composite { id, items } => {
            if items.is_empty() {
                errors.push(ValidationError::EmptyCollection(format!("{id}.items")));
            }
            for item in items {
                validate_into(item, errors);
            }
        }
        VisualSpec::Graph {
            id, nodes, edges, ..
        } => {
            if nodes.is_empty() {
                errors.push(ValidationError::EmptyCollection(format!("{id}.nodes")));
                return;
            }
            let ids = check_unique(nodes.iter().map(|n| n.id.as_str()), errors);
            let mut indeg: BTreeMap<&str, usize> = ids.iter().map(|k| (*k, 0)).collect();
            let mut adj: BTreeMap<&str, Vec<&str>> = ids.iter().map(|k| (*k, Vec::new())).collect();

            for edge in edges {
                let mut valid = true;
                if !ids.contains(edge.from.as_str()) {
                    errors.push(ValidationError::DanglingEdgeEndpoint {
                        edge: format!("{}->{}", edge.from, edge.to),
                        missing: edge.from.clone(),
                    });
                    valid = false;
                }
                if !ids.contains(edge.to.as_str()) {
                    errors.push(ValidationError::DanglingEdgeEndpoint {
                        edge: format!("{}->{}", edge.from, edge.to),
                        missing: edge.to.clone(),
                    });
                    valid = false;
                }
                if valid {
                    if let Some(list) = adj.get_mut(edge.from.as_str()) {
                        list.push(edge.to.as_str());
                    }
                    if let Some(deg) = indeg.get_mut(edge.to.as_str()) {
                        *deg += 1;
                    }
                }
            }

            let mut queue: Vec<&str> = indeg
                .iter()
                .filter_map(|(k, &d)| if d == 0 { Some(*k) } else { None })
                .collect();
            let mut visited = 0usize;
            while let Some(cur) = queue.pop() {
                visited += 1;
                if let Some(neighbors) = adj.get(cur) {
                    for &next in neighbors {
                        if let Some(deg) = indeg.get_mut(next) {
                            *deg -= 1;
                            if *deg == 0 {
                                queue.push(next);
                            }
                        }
                    }
                }
            }
            if visited != ids.len() {
                errors.push(ValidationError::CycleDetected {
                    spec_id: id.clone(),
                });
            }
        }
    }
}

fn check_unique<'a>(
    iter: impl Iterator<Item = &'a str>,
    errors: &mut Vec<ValidationError>,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    for id in iter {
        if !seen.insert(id) {
            errors.push(ValidationError::DuplicateId(String::from(id)));
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn node(id: &str, layer: usize) -> GraphNode {
        GraphNode {
            id: String::from(id),
            layer,
            label: String::from(id),
            sub: String::new(),
            tone: Tone::Accent,
            shape: NodeShape::Box,
            meter: None,
            hidden: false,
        }
    }

    fn edge(from: &str, to: &str) -> GraphEdge {
        GraphEdge {
            from: String::from(from),
            to: String::from(to),
            tone: Tone::Accent,
            dashed: false,
            active: true,
            bidir: false,
            label: None,
        }
    }

    #[test]
    fn validates_acyclic_graph() {
        let g = VisualSpec::Graph {
            id: String::from("ok"),
            direction_hint: None,
            compact: false,
            nodes: vec![node("a", 0), node("b", 1)],
            edges: vec![edge("a", "b")],
            footer: String::new(),
        };
        assert!(validate(&g).is_ok());
    }

    #[test]
    fn catches_duplicate_dangling_and_cycle() {
        let dup = VisualSpec::Graph {
            id: String::from("dup"),
            direction_hint: None,
            compact: false,
            nodes: vec![node("a", 0), node("a", 1)],
            edges: vec![],
            footer: String::new(),
        };
        assert!(matches!(
            validate(&dup).unwrap_err().as_slice(),
            [ValidationError::DuplicateId(_)]
        ));

        let dangling = VisualSpec::Graph {
            id: String::from("dang"),
            direction_hint: None,
            compact: false,
            nodes: vec![node("a", 0)],
            edges: vec![edge("a", "missing")],
            footer: String::new(),
        };
        assert!(matches!(
            validate(&dangling).unwrap_err().as_slice(),
            [ValidationError::DanglingEdgeEndpoint { .. }]
        ));

        let cycle = VisualSpec::Graph {
            id: String::from("cyc"),
            direction_hint: None,
            compact: false,
            nodes: vec![node("a", 0), node("b", 1)],
            edges: vec![edge("a", "b"), edge("b", "a")],
            footer: String::new(),
        };
        assert!(matches!(
            validate(&cycle).unwrap_err().as_slice(),
            [ValidationError::CycleDetected { .. }]
        ));
    }

    #[test]
    fn fnv1a_is_deterministic() {
        assert_eq!(fnv1a_32(b"mosoti-web"), fnv1a_32(b"mosoti-web"));
        assert_ne!(fnv1a_32(b"a"), fnv1a_32(b"b"));
    }
}
