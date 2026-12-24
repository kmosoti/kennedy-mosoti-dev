//! A small moving architecture diagram: boxes, wires, and things that travel
//! along the wires.

use crate::pen::{Align, Ink, Pen, Surface, ease, mix, pick};
use crate::stage::{Env, Scene};
use std::collections::HashMap;
use web_sys::HtmlElement;

pub struct Node {
    pub key: char,
    pub label: &'static str,
    pub note: &'static str,
    pub x: f64,
    pub y: f64,
}

pub const fn node(key: char, label: &'static str, note: &'static str, x: f64, y: f64) -> Node {
    Node {
        key,
        label,
        note,
        x,
        y,
    }
}

pub struct Plan {
    pub nodes: &'static [Node],
    pub wires: &'static [(char, char)],
    /// A wire that runs under the others, back to the start.
    pub back: Option<(char, char)>,
}

struct Traveller {
    route: Vec<char>,
    leg: usize,
    p: f64,
    ink: Ink,
    ambient: bool,
}

pub struct Diagram {
    surface: Surface,
    plan: &'static Plan,
    travellers: Vec<Traveller>,
    glow: HashMap<char, f64>,
    idle: f64,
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
            idle: 0.0,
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
            ambient: false,
        });
    }

    fn spots(&self, pen: &Pen) -> HashMap<char, Spot> {
        let (w, h) = (self.surface.w, self.surface.h);
        let small = w < 560.0;
        pen.font(if small { 14.0 } else { 17.0 }, 700);
        let (least, room, tall) = if small {
            (70.0, 10.0, 48.0)
        } else {
            (126.0, 30.0, 64.0)
        };
        self.plan
            .nodes
            .iter()
            .map(|n| {
                let bw = (pen.width_of(n.label) + room).max(least);
                let edge = bw / 2.0 + 3.0;
                let x = (n.x * w).min(w - edge).max(edge);
                (n.key, (x, n.y * h, bw, tall))
            })
            .collect()
    }

    fn step(&mut self, dt: f64, calm: bool) {
        self.idle += dt;
        if !calm && self.idle > 1.5 && !self.plan.wires.is_empty() {
            self.idle = 0.0;
            let wire = self.plan.wires[pick(self.plan.wires.len())];
            if self.cut != Some(wire) {
                self.travellers.push(Traveller {
                    route: vec![wire.0, wire.1],
                    leg: 0,
                    p: 0.0,
                    ink: Ink::Line,
                    ambient: true,
                });
            }
        }
        for glow in self.glow.values_mut() {
            *glow = (*glow - dt * 1.6).max(0.0);
        }
        let glow = &mut self.glow;
        self.travellers.retain_mut(|t| {
            t.p += dt * if calm { 30.0 } else { 2.2 };
            if t.p < 1.0 {
                return true;
            }
            t.p = 0.0;
            t.leg += 1;
            if !t.ambient
                && let Some(key) = t.route.get(t.leg)
            {
                glow.insert(*key, 1.0);
            }
            t.leg + 1 < t.route.len()
        });
    }

    fn draw(&self, pen: &Pen) {
        let spots = self.spots(pen);
        let small = self.surface.w < 560.0;
        let place = |k: &char| spots.get(k).copied();
        for wire in self.plan.wires {
            let (Some(a), Some(b)) = (place(&wire.0), place(&wire.1)) else {
                continue;
            };
            let cut = self.cut == Some(*wire);
            if cut {
                pen.dashes(4.0, 10.0);
            }
            let ink = if cut { Ink::Bad } else { Ink::Muted };
            pen.line(&[(a.0, a.1), (b.0, b.1)], ink, 3.0);
            pen.no_dashes();
        }
        if let Some((a, b)) = self.plan.back
            && let (Some(a), Some(b)) = (place(&a), place(&b))
        {
            let low = self.surface.h - 8.0;
            let under = [(a.0, a.1), (a.0, low), (b.0, low), (b.0, b.1)];
            pen.line(&under, Ink::Muted, 3.0);
        }
        for t in &self.travellers {
            let (Some(a), Some(b)) = (
                t.route.get(t.leg).and_then(place),
                t.route.get(t.leg + 1).and_then(place),
            ) else {
                continue;
            };
            let (x, y) = mix((a.0, a.1), (b.0, b.1), ease(t.p));
            if t.ambient {
                pen.dot(x, y, 5.0, t.ink);
            } else {
                pen.ring(x, y, 9.0, t.ink);
            }
        }
        for n in self.plan.nodes {
            let Some((x, y, w, h)) = place(&n.key) else {
                continue;
            };
            let glow = self.glow.get(&n.key).copied().unwrap_or(0.0);
            let hot = glow > 0.05 || self.active == Some(n.key);
            let (back, name, note) = if hot {
                (Ink::Duck, Ink::Night, Ink::Night)
            } else {
                (Ink::Bg, Ink::Text, Ink::Muted)
            };
            pen.at(x, y, 1.0 + glow * 0.08, 0.0, || {
                pen.boxed(-w / 2.0, -h / 2.0, w, h, 6.0, back);
                if small {
                    pen.text(n.label, 0.0, 5.0, 14.0, 700, name, Align::Center);
                } else {
                    pen.text(n.label, 0.0, -3.0, 17.0, 700, name, Align::Center);
                    pen.text(n.note, 0.0, 17.0, 14.0, 400, note, Align::Center);
                }
            });
        }
    }
}

impl Scene for Diagram {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn frame(&mut self, env: &Env, dt: f64, _t: f64) {
        self.step(dt, env.calm);
        let pen = env.pen(&mut self.surface);
        self.draw(&pen);
    }
}
