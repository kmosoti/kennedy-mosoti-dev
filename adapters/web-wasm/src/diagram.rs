//! A small architecture diagram: boxes, wires, and whatever a visitor has just
//! sent along them.

use crate::pen::{Align, Ink, Pen, Surface, ease, mix};
use crate::stage::{Env, Scene, Tick};
use std::collections::HashMap;
use web_sys::HtmlElement;

/// Below this width the notes go, and the boxes shrink.
const NARROW: f64 = 560.0;
const ROW_GAP: f64 = 16.0;

pub struct Node {
    pub key: char,
    pub label: &'static str,
    pub note: &'static str,
    /// From 0 at the left edge to 1 at the right.
    pub x: f64,
    /// 0 is the top row and 1 the bottom one.
    pub row: f64,
}

pub const fn node(key: char, label: &'static str, note: &'static str, x: f64, row: f64) -> Node {
    Node {
        key,
        label,
        note,
        x,
        row,
    }
}

pub struct Plan {
    pub nodes: &'static [Node],
    pub wires: &'static [(char, char)],
    /// A wire that runs under the others, back to the start.
    pub back: Option<(char, char)>,
}

impl Plan {
    /// The longest way through from the first box.
    pub fn route(&self) -> String {
        let mut route = String::new();
        for (from, to) in self.wires {
            if route.is_empty() {
                route.push(*from);
            }
            if route.ends_with(*from) {
                route.push(*to);
            }
        }
        route
    }
}

struct Traveller {
    route: Vec<char>,
    leg: usize,
    p: f64,
    ink: Ink,
}

pub struct Diagram {
    surface: Surface,
    plan: &'static Plan,
    travellers: Vec<Traveller>,
    glow: HashMap<char, f64>,
    pub cut: Option<(char, char)>,
    pub active: Option<char>,
}

type Spot = (f64, f64, f64, f64);

impl Diagram {
    pub fn new(surface: Surface, plan: &'static Plan) -> Self {
        Self {
            surface,
            plan,
            travellers: Vec::new(),
            glow: HashMap::new(),
            cut: None,
            active: None,
        }
    }

    pub fn show(&mut self, plan: &'static Plan) {
        self.plan = plan;
        self.travellers.clear();
        self.glow.clear();
        self.cut = None;
        self.active = None;
    }

    /// Sends something through the nodes named in `route`, in order.
    pub fn send(&mut self, route: &str, ink: Ink) {
        self.travellers.push(Traveller {
            route: route.chars().collect(),
            leg: 0,
            p: 0.0,
            ink,
        });
    }

    fn spots(&self, pen: &Pen) -> HashMap<char, Spot> {
        let small = self.surface.w < NARROW;
        let (size, room, tall) = if small {
            (14.0, 16.0, 48.0)
        } else {
            (17.0, 24.0, 64.0)
        };
        self.plan
            .nodes
            .iter()
            .map(|n| {
                pen.font(size, 600);
                let mut words = pen.width_of(n.label);
                if !small {
                    pen.mono(14.0);
                    words = words.max(pen.width_of(n.note));
                }
                let bw = ((words + room) / 2.0).ceil() * 2.0;
                let x = bw / 2.0 + n.x * (self.surface.w - bw);
                let y = tall / 2.0 + n.row * (tall + ROW_GAP);
                (n.key, (x.round(), y, bw, tall))
            })
            .collect()
    }

    fn step(&mut self, dt: f64, calm: bool) {
        for glow in self.glow.values_mut() {
            *glow -= dt * 1.6;
        }
        self.glow.retain(|_, glow| *glow > 0.0);
        let glow = &mut self.glow;
        self.travellers.retain_mut(|t| {
            t.p += dt * if calm { 30.0 } else { 2.2 };
            if t.p < 1.0 {
                return true;
            }
            t.p = 0.0;
            t.leg += 1;
            if let Some(key) = t.route.get(t.leg) {
                glow.insert(*key, 1.0);
            }
            t.leg + 1 < t.route.len()
        });
    }

    fn draw(&self, pen: &Pen, calm: bool) {
        let spots = self.spots(pen);
        let small = self.surface.w < NARROW;
        let place = |k: &char| spots.get(k).copied();
        for wire in self.plan.wires {
            let (Some(a), Some(b)) = (place(&wire.0), place(&wire.1)) else {
                continue;
            };
            let cut = self.cut == Some(*wire);
            if cut {
                pen.dashes(4.0, 8.0);
            }
            let ink = if cut { Ink::Bad } else { Ink::Line };
            pen.line(&[(a.0, a.1), (b.0, b.1)], ink, 2.0);
            pen.no_dashes();
        }
        if let Some((a, b)) = self.plan.back
            && let (Some(a), Some(b)) = (place(&a), place(&b))
        {
            let low = a.1 + a.3 / 2.0 + ROW_GAP * 2.0;
            let under = [(a.0, a.1), (a.0, low), (b.0, low), (b.0, b.1)];
            pen.line(&under, Ink::Line, 2.0);
        }
        for t in &self.travellers {
            let (Some(a), Some(b)) = (
                t.route.get(t.leg).and_then(place),
                t.route.get(t.leg + 1).and_then(place),
            ) else {
                continue;
            };
            let (x, y) = mix((a.0, a.1), (b.0, b.1), ease(t.p));
            pen.dot(x, y, 6.0, t.ink);
        }
        for n in self.plan.nodes {
            let Some((x, y, w, h)) = place(&n.key) else {
                continue;
            };
            let glow = self.glow.get(&n.key).copied().unwrap_or(0.0);
            let (back, edge, name, note) = if glow > 0.0 || self.active == Some(n.key) {
                (Ink::Accent, Ink::Accent, Ink::OnAccent, Ink::OnAccent)
            } else {
                (Ink::Surface, Ink::Line, Ink::Text, Ink::Muted)
            };
            let grow = if calm { 1.0 } else { 1.0 + glow * 0.06 };
            pen.at(x, y, grow, 0.0, || {
                // Half a pixel in, so a one pixel edge stays sharp.
                pen.trace_box(0.5 - w / 2.0, 0.5 - h / 2.0, w - 1.0, h - 1.0, [8.0; 4]);
                pen.fill(back);
                pen.c.fill();
                pen.stroke(edge, 1.0);
                pen.c.stroke();
                if small {
                    pen.words(n.label, 5.0, 14.0, name);
                } else {
                    pen.words(n.label, -3.0, 17.0, name);
                    pen.note(n.note, 0.0, 18.0, 14.0, note, Align::Center);
                }
            });
        }
    }
}

impl Scene for Diagram {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn busy(&self) -> bool {
        !self.travellers.is_empty() || !self.glow.is_empty()
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        self.step(tick.dt, env.calm);
        let pen = env.pen(&mut self.surface);
        self.draw(&pen, env.calm);
    }
}
