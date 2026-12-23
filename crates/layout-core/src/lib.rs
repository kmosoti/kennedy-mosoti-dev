#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use graph_ir::{Direction, GraphNode, NodeShape, Tone, ValidationError, VisualSpec};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn cx(self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn cy(self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn overlaps(self, other: Rect) -> bool {
        let ix = self.x.max(other.x) < (self.x + self.w).min(other.x + other.w) - 0.5;
        let iy = self.y.max(other.y) < (self.y + self.h).min(other.y + other.h) - 0.5;
        ix && iy
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedNode {
    pub id: String,
    pub layer: usize,
    pub label: String,
    pub sub: String,
    pub tone: Tone,
    pub shape: NodeShape,
    pub meter: Option<f32>,
    pub hidden: bool,
    pub rect: Rect,
    pub sub_row: usize,
    pub sub_rows: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EdgePath {
    Cubic {
        p0: Point,
        c1: Point,
        c2: Point,
        p3: Point,
    },
    Polyline {
        points: Vec<Point>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutedEdge {
    pub from: String,
    pub to: String,
    pub tone: Tone,
    pub dashed: bool,
    pub active: bool,
    pub bidir: bool,
    pub label: Option<String>,
    pub label_pos: Point,
    pub path: EdgePath,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphLayout {
    pub id: String,
    pub direction: Direction,
    pub width: f32,
    pub height: f32,
    pub nodes: Vec<PlacedNode>,
    pub edges: Vec<RoutedEdge>,
    pub footer: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    NotAGraph,
    InvalidSpec(Vec<ValidationError>),
}

pub fn layout_graph(spec: &VisualSpec, container_width: f32) -> Result<GraphLayout, LayoutError> {
    graph_ir::validate(spec).map_err(LayoutError::InvalidSpec)?;
    let VisualSpec::Graph {
        id,
        direction_hint,
        compact,
        nodes,
        edges,
        footer,
    } = spec
    else {
        return Err(LayoutError::NotAGraph);
    };

    let width = container_width.clamp(300.0, 760.0);
    let direction = direction_hint.unwrap_or(if width < 560.0 {
        Direction::Down
    } else {
        Direction::Right
    });

    let mut layers: BTreeMap<usize, Vec<&GraphNode>> = BTreeMap::new();
    for node in nodes {
        layers.entry(node.layer).or_default().push(node);
    }

    // Deterministic barycenter crossing reduction against predecessor layer order.
    // Compact topologies preserve explicit spec order (0..N) so sequential scale-out
    // animations reveal left-to-right without interleaving hidden/visible nodes.
    let layer_keys: Vec<usize> = layers.keys().copied().collect();
    if !*compact {
        let mut prev_pos: BTreeMap<&str, usize> = BTreeMap::new();
        for (li, &lk) in layer_keys.iter().enumerate() {
            if li > 0
                && let Some(items) = layers.get_mut(&lk)
            {
                items.sort_by(|a, b| {
                    let ba = barycenter(a.id.as_str(), edges, &prev_pos);
                    let bb = barycenter(b.id.as_str(), edges, &prev_pos);
                    ba.total_cmp(&bb).then_with(|| a.id.cmp(&b.id))
                });
            }
            prev_pos.clear();
            if let Some(items) = layers.get(&lk) {
                for (idx, n) in items.iter().enumerate() {
                    prev_pos.insert(n.id.as_str(), idx);
                }
            }
        }
    }

    let (placed, height) = if *compact {
        place_compact(&layer_keys, &layers, width)
    } else if direction == Direction::Right {
        place_right(&layer_keys, &layers, width)
    } else {
        place_down(&layer_keys, &layers, width)
    };

    let by_id: BTreeMap<&str, &PlacedNode> = placed.iter().map(|n| (n.id.as_str(), n)).collect();
    let routed = edges
        .iter()
        .filter_map(|e| {
            let a = by_id.get(e.from.as_str())?;
            let b = by_id.get(e.to.as_str())?;
            if a.hidden || b.hidden {
                return None;
            }
            let (path, label_pos) = route_edge(a, b, direction, width);
            Some(RoutedEdge {
                from: e.from.clone(),
                to: e.to.clone(),
                tone: e.tone,
                dashed: e.dashed,
                active: e.active,
                bidir: e.bidir,
                label: e.label.clone(),
                label_pos,
                path,
            })
        })
        .collect();

    Ok(GraphLayout {
        id: id.clone(),
        direction,
        width,
        height,
        nodes: placed,
        edges: routed,
        footer: footer.clone(),
    })
}

fn barycenter(node_id: &str, edges: &[graph_ir::GraphEdge], prev: &BTreeMap<&str, usize>) -> f32 {
    let mut sum = 0.0f32;
    let mut count = 0u32;
    for e in edges {
        if e.to == node_id
            && let Some(&pos) = prev.get(e.from.as_str())
        {
            sum += pos as f32;
            count += 1;
        }
    }
    if count == 0 {
        f32::MAX
    } else {
        sum / (count as f32)
    }
}

fn place_compact(
    keys: &[usize],
    layers: &BTreeMap<usize, Vec<&GraphNode>>,
    width: f32,
) -> (Vec<PlacedNode>, f32) {
    let pad_x = 16.0;
    let mut cur_y = 28.0;
    let mut out = Vec::new();
    for (li, &lk) in keys.iter().enumerate() {
        let items = &layers[&lk];
        let per_row = if width < 440.0 {
            items.len().min(8)
        } else {
            items.len().min(16)
        }
        .max(1);
        let rows = items.len().div_ceil(per_row);
        let size = if width < 440.0 {
            22.0
        } else if items.len() > 12 {
            24.0
        } else {
            30.0
        };
        for r in 0..rows {
            let start = r * per_row;
            let end = (start + per_row).min(items.len());
            let slice = &items[start..end];
            let step = (width - pad_x * 2.0) / (slice.len().max(1) as f32);
            for (idx, n) in slice.iter().enumerate() {
                let cx = pad_x + step * (idx as f32 + 0.5);
                out.push(to_placed(
                    n,
                    Rect {
                        x: cx - size * 0.5,
                        y: cur_y,
                        w: size,
                        h: size,
                    },
                    r,
                    rows,
                ));
            }
            cur_y += size + 16.0;
        }
        if li + 1 < keys.len() {
            cur_y += 58.0;
        }
    }
    (out, cur_y + 6.0)
}

fn place_right(
    keys: &[usize],
    layers: &BTreeMap<usize, Vec<&GraphNode>>,
    width: f32,
) -> (Vec<PlacedNode>, f32) {
    let pad_x = 16.0;
    let pad_y = 20.0;
    let lc = keys.len().max(1) as f32;
    let gap = if keys.len() > 1 {
        ((width - pad_x * 2.0 - lc * 124.0) / (lc - 1.0)).clamp(54.0, 92.0)
    } else {
        0.0
    };
    let box_w = ((width - pad_x * 2.0 - gap * (lc - 1.0)) / lc).clamp(104.0, 152.0);
    let box_h = 54.0;
    let row_gap = 14.0;
    let max_h = keys
        .iter()
        .map(|lk| {
            let c = layers[lk].len() as f32;
            c * box_h + (c - 1.0).max(0.0) * row_gap
        })
        .fold(box_h, f32::max);

    let mut out = Vec::new();
    for (li, &lk) in keys.iter().enumerate() {
        let items = &layers[&lk];
        let col_h = items.len() as f32 * box_h + (items.len().saturating_sub(1) as f32) * row_gap;
        let start_y = pad_y + (max_h - col_h) * 0.5;
        let x = pad_x + (li as f32) * (box_w + gap);
        for (idx, n) in items.iter().enumerate() {
            out.push(to_placed(
                n,
                Rect {
                    x,
                    y: start_y + (idx as f32) * (box_h + row_gap),
                    w: box_w,
                    h: box_h,
                },
                0,
                1,
            ));
        }
    }
    (out, max_h + pad_y * 2.0)
}

fn place_down(
    keys: &[usize],
    layers: &BTreeMap<usize, Vec<&GraphNode>>,
    width: f32,
) -> (Vec<PlacedNode>, f32) {
    let pad_x = 20.0;
    let box_h = 50.0;
    let layer_gap = 44.0;
    let node_gap = 12.0;
    let mut cur_y = 16.0;
    let mut out = Vec::new();
    for &lk in keys {
        let items = &layers[&lk];
        let max_cols = if items.len() == 1 {
            1
        } else if width < 380.0 {
            2
        } else {
            items.len().min(3)
        };
        let rows = items.len().div_ceil(max_cols);
        for r in 0..rows {
            let start = r * max_cols;
            let end = (start + max_cols).min(items.len());
            let slice = &items[start..end];
            let count = slice.len() as f32;
            let box_w = (width - pad_x * 2.0 - node_gap * (count - 1.0)) / count;
            for (idx, n) in slice.iter().enumerate() {
                out.push(to_placed(
                    n,
                    Rect {
                        x: pad_x + (idx as f32) * (box_w + node_gap),
                        y: cur_y,
                        w: box_w,
                        h: box_h,
                    },
                    r,
                    rows,
                ));
            }
            cur_y += box_h + if r + 1 < rows { 10.0 } else { layer_gap };
        }
    }
    (out, cur_y - layer_gap + 18.0)
}

fn to_placed(n: &GraphNode, rect: Rect, sub_row: usize, sub_rows: usize) -> PlacedNode {
    PlacedNode {
        id: n.id.clone(),
        layer: n.layer,
        label: n.label.clone(),
        sub: n.sub.clone(),
        tone: n.tone,
        shape: n.shape,
        meter: n.meter,
        hidden: n.hidden,
        rect,
        sub_row,
        sub_rows,
    }
}

fn route_edge(a: &PlacedNode, b: &PlacedNode, dir: Direction, width: f32) -> (EdgePath, Point) {
    if dir == Direction::Right {
        let p0 = Point {
            x: a.rect.x + a.rect.w,
            y: a.rect.cy(),
        };
        let p3 = Point {
            x: b.rect.x,
            y: b.rect.cy(),
        };
        let dx = ((p3.x - p0.x) * 0.5).max(24.0);
        return (
            EdgePath::Cubic {
                p0,
                c1: Point {
                    x: p0.x + dx,
                    y: p0.y,
                },
                c2: Point {
                    x: p3.x - dx,
                    y: p3.y,
                },
                p3,
            },
            Point {
                x: (p0.x + p3.x) * 0.5,
                y: (p0.y + p3.y) * 0.5,
            },
        );
    }

    if a.sub_rows > 1 && a.sub_row + 1 < a.sub_rows {
        let is_left = a.rect.cx() < width * 0.5;
        let sx = if is_left {
            a.rect.x
        } else {
            a.rect.x + a.rect.w
        };
        let sy = a.rect.cy();
        let gx = if is_left { 7.0 } else { width - 7.0 };
        let tx = b.rect.cx() + if is_left { -b.rect.w } else { b.rect.w } * 0.25;
        let ty = b.rect.y;
        let mid_y = ty - 18.0;
        return (
            EdgePath::Polyline {
                points: alloc::vec![
                    Point { x: sx, y: sy },
                    Point { x: gx, y: sy },
                    Point { x: gx, y: mid_y },
                    Point { x: tx, y: mid_y },
                    Point { x: tx, y: ty },
                ],
            },
            Point {
                x: (gx + tx) * 0.5,
                y: mid_y,
            },
        );
    }

    let p0 = Point {
        x: a.rect.cx(),
        y: a.rect.y + a.rect.h,
    };
    let p3 = Point {
        x: b.rect.cx(),
        y: b.rect.y,
    };
    let dy = ((p3.y - p0.y) * 0.5).max(18.0);
    (
        EdgePath::Cubic {
            p0,
            c1: Point {
                x: p0.x,
                y: p0.y + dy,
            },
            c2: Point {
                x: p3.x,
                y: p3.y - dy,
            },
            p3,
        },
        Point {
            x: (p0.x + p3.x) * 0.5,
            y: (p0.y + p3.y) * 0.5,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use graph_ir::GraphEdge;

    fn sample_fabric() -> VisualSpec {
        let mk = |id: &str, layer: usize| GraphNode {
            id: String::from(id),
            layer,
            label: String::from(id),
            sub: String::new(),
            tone: Tone::Accent,
            shape: NodeShape::Box,
            meter: None,
            hidden: false,
        };
        let ed = |from: &str, to: &str| GraphEdge {
            from: String::from(from),
            to: String::from(to),
            tone: Tone::Accent,
            dashed: false,
            active: true,
            bidir: false,
            label: None,
        };
        VisualSpec::Graph {
            id: String::from("fabric"),
            direction_hint: None,
            compact: false,
            nodes: vec![
                mk("h1", 0),
                mk("h2", 0),
                mk("h3", 0),
                mk("h4", 0),
                mk("spindle", 1),
                mk("server", 2),
            ],
            edges: vec![
                ed("h1", "spindle"),
                ed("h2", "spindle"),
                ed("h3", "spindle"),
                ed("h4", "spindle"),
                ed("spindle", "server"),
            ],
            footer: String::new(),
        }
    }

    fn assert_no_overlap(layout: &GraphLayout) {
        for i in 0..layout.nodes.len() {
            for j in (i + 1)..layout.nodes.len() {
                assert!(
                    !layout.nodes[i].rect.overlaps(layout.nodes[j].rect),
                    "overlap between {} and {}",
                    layout.nodes[i].id,
                    layout.nodes[j].id
                );
            }
        }
    }

    #[test]
    fn desktop_right_and_mobile_down_have_no_overlaps() {
        let spec = sample_fabric();
        let desk = layout_graph(&spec, 720.0).unwrap();
        assert_eq!(desk.direction, Direction::Right);
        assert_no_overlap(&desk);

        let mob = layout_graph(&spec, 340.0).unwrap();
        assert_eq!(mob.direction, Direction::Down);
        assert_no_overlap(&mob);
        // Wrapped sub-row edges use gutter Polyline routing on narrow mobile.
        assert!(
            mob.edges
                .iter()
                .any(|e| matches!(e.path, EdgePath::Polyline { .. }))
        );
    }

    #[test]
    fn rejects_non_graph_spec() {
        let spec = VisualSpec::Layers {
            id: String::from("l"),
            title: String::new(),
            bands: vec![],
        };
        assert!(layout_graph(&spec, 600.0).is_err());
    }

    #[test]
    fn compact_hidden_nodes_hide_incident_edges_and_preserve_order() {
        let mut nodes = Vec::new();
        for i in 0..4usize {
            nodes.push(GraphNode {
                id: alloc::format!("sh{i}"),
                layer: 0,
                label: alloc::format!("SH{}", i + 1),
                sub: String::new(),
                tone: if i >= 2 { Tone::Accent } else { Tone::Neutral },
                shape: NodeShape::Square,
                meter: None,
                hidden: i >= 2,
            });
        }
        for i in 0..16usize {
            nodes.push(GraphNode {
                id: alloc::format!("ix{i}"),
                layer: 1,
                label: alloc::format!("I{}", i + 1),
                sub: String::new(),
                tone: if i >= 2 { Tone::Accent } else { Tone::Neutral },
                shape: NodeShape::Circle,
                meter: None,
                hidden: i >= 8,
            });
        }
        let mut edges = Vec::new();
        for si in 0..4usize {
            for ii in 0..16usize {
                if (si + ii).is_multiple_of(3) || (si < 2 && ii < 2) {
                    edges.push(GraphEdge {
                        from: alloc::format!("sh{si}"),
                        to: alloc::format!("ix{ii}"),
                        tone: Tone::Accent,
                        dashed: false,
                        active: true,
                        bidir: false,
                        label: None,
                    });
                }
            }
        }
        let spec = VisualSpec::Graph {
            id: String::from("splunk-topo"),
            direction_hint: Some(Direction::Down),
            compact: true,
            nodes,
            edges,
            footer: String::new(),
        };
        let layout = layout_graph(&spec, 560.0).unwrap();
        assert_no_overlap(&layout);
        let l1_ids: Vec<&str> = layout
            .nodes
            .iter()
            .filter(|n| n.layer == 1)
            .map(|n| n.id.as_str())
            .collect();
        let expected: Vec<String> = (0..16).map(|i| alloc::format!("ix{i}")).collect();
        let expected_refs: Vec<&str> = expected.iter().map(String::as_str).collect();
        assert_eq!(l1_ids, expected_refs);

        let hidden_ids: alloc::collections::BTreeSet<&str> = layout
            .nodes
            .iter()
            .filter(|n| n.hidden)
            .map(|n| n.id.as_str())
            .collect();
        assert!(!hidden_ids.is_empty());
        for e in &layout.edges {
            assert!(!hidden_ids.contains(e.from.as_str()));
            assert!(!hidden_ids.contains(e.to.as_str()));
        }
        let visible_expected = (0..2usize)
            .flat_map(|si| (0..8usize).map(move |ii| (si, ii)))
            .filter(|(si, ii)| (si + ii).is_multiple_of(3) || (*si < 2 && *ii < 2))
            .count();
        assert_eq!(layout.edges.len(), visible_expected);
    }
}
