//! The turning planet at the top of the home page. Visitors can spin it, poke
//! and plant servers, and throw the duck. The gardener looks after the rest.
//! With nobody around it slows to a stop, and the gardener has a nap.

mod draw;
mod motion;
mod touch;

use crate::pen::{Surface, dist, rnd};
use crate::stage::{Env, Scene, Stage, Tick, all, html, local, set_text};
use sim_kernel::gardener::{Gardener, Need};
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Document, HtmlElement, PointerEvent};

const RADIUS: f64 = 1250.0;
const TOP: f64 = 258.0;
const VIEW_H: f64 = 470.0;
/// How far the panel comes up over the ground, in CSS pixels.
const OVERLAP: f64 = 96.0;
/// Degrees per second while a visitor is around but not spinning it.
const IDLE_SPIN: f64 = -1.7;
/// Seconds it turns for when the page opens. Coming to rest takes about two
/// more, which keeps the whole opening under five.
const OPENING: f64 = 2.5;

/// An angle brought into -180 to 180 degrees.
fn wrap(a: f64) -> f64 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

/// Where a point in the scene is relative to the ground: degrees from the top
/// of the planet, and height above the surface.
fn polar(p: (f64, f64)) -> (f64, f64) {
    let up = TOP + RADIUS - p.1;
    (p.0.atan2(up).to_degrees(), p.0.hypot(up) - RADIUS)
}

/// The distance along the ground covered by an angle.
fn along(deg: f64) -> f64 {
    deg.abs().to_radians() * RADIUS
}

struct Server {
    angle: f64,
    w: f64,
    h: f64,
    lift: f64,
    lift_v: f64,
    lean: f64,
    lean_v: f64,
    size: f64,
    need: Option<Need>,
    joy: f64,
    seed: f64,
}

impl Server {
    fn new(angle: f64, w: f64, h: f64, size: f64) -> Self {
        Self {
            angle,
            w,
            h,
            lift: 0.0,
            lift_v: 0.0,
            lean: 0.0,
            lean_v: 0.0,
            size,
            need: None,
            joy: 0.0,
            seed: rnd(0.0, 4.0),
        }
    }
}

struct Duck {
    at: (f64, f64),
    v: (f64, f64),
    turn: f64,
    turn_v: f64,
}

pub struct Planet {
    surface: Surface,
    doc: Document,
    calm: bool,
    /// Height of the canvas that the scene is composed for. The rest of it is
    /// behind the panel.
    window: f64,
    scale: f64,
    /// Degrees either side of the top that fit on screen.
    view: f64,
    spin: f64,
    spin_v: f64,
    pointer: Option<(f64, f64)>,
    drag: Option<touch::Drag>,
    servers: Vec<Server>,
    stars: Vec<(f64, f64, f64)>,
    duck: Duck,
    mind: Gardener,
    /// The gardener's place on the ground, in the planet's own degrees.
    angle: f64,
    facing: f64,
    stride: f64,
    target: Option<usize>,
    next_trouble: f64,
}

pub fn wire(stage: &mut Stage, doc: &Document, calm: bool) {
    let Some(surface) = Surface::by_id(doc, "world") else {
        return;
    };
    let planet = Rc::new(RefCell::new(Planet::new(surface, doc.clone(), calm)));
    touch::wire(&planet, doc);
    stage.add(planet);
}

impl Planet {
    fn new(surface: Surface, doc: Document, calm: bool) -> Self {
        const GAPS: [f64; 5] = [4.6, 5.4, 3.7, 5.9, 4.1];
        const SIZES: [(f64, f64); 7] = [
            (54.0, 66.0),
            (46.0, 98.0),
            (62.0, 78.0),
            (46.0, 122.0),
            (54.0, 58.0),
            (50.0, 106.0),
            (58.0, 72.0),
        ];
        let mut servers = Vec::new();
        let mut angle = 0.0;
        while angle < 356.0 {
            let i = servers.len();
            let (w, h) = SIZES[i % SIZES.len()];
            servers.push(Server::new(angle, w, h, 1.0));
            angle += GAPS[i % GAPS.len()];
        }
        let stars = (0..34)
            .map(|i| {
                let n = f64::from(i);
                (n * 137.5 % 360.0, 60.0 + n * 83.0 % 430.0, n % 3.0)
            })
            .collect();
        Self {
            surface,
            doc,
            calm,
            window: VIEW_H,
            scale: 1.0,
            view: 30.0,
            spin: 0.0,
            spin_v: if calm { 0.0 } else { IDLE_SPIN },
            pointer: None,
            drag: None,
            servers,
            stars,
            duck: Duck {
                at: (520.0, 120.0),
                v: if calm { (0.0, 0.0) } else { (22.0, 6.0) },
                turn: -0.2,
                turn_v: 0.0,
            },
            mind: Gardener::default(),
            angle: -6.0,
            facing: 1.0,
            stride: 0.0,
            target: None,
            next_trouble: 3.0,
        }
    }

    fn say(&self, text: &str) {
        if let Some(el) = html(&self.doc, "say") {
            set_text(&el, text);
        }
    }

    fn show_mood(&self) {
        let mood = self.mind.mood;
        for el in all(&self.doc, "#mind [data-mood]") {
            let on = el.get_attribute("data-mood").as_deref() == Some(mood.slug());
            let _ = el.class_list().toggle_with_force("on", on);
        }
        if let Some(el) = html(&self.doc, "thought") {
            let need = self.target.and_then(|i| self.servers[i].need);
            set_text(&el, mood.thought(need));
        }
    }

    fn to_scene(&self, p: (f64, f64)) -> (f64, f64) {
        (
            (p.0 - self.surface.w / 2.0) / self.scale,
            (p.1 - self.window) / self.scale + VIEW_H,
        )
    }

    fn locate(&self, e: &PointerEvent) -> (f64, f64) {
        self.to_scene(local(&self.surface.canvas, e))
    }

    fn on_duck(&self, p: (f64, f64)) -> bool {
        dist(p, self.duck.at) < 62.0
    }

    /// Degrees from the top of the planet as the visitor sees it.
    fn seen_at(&self, angle: f64) -> f64 {
        wrap(angle + self.spin)
    }

    fn server_under(&self, p: (f64, f64)) -> Option<usize> {
        let (a, height) = polar(p);
        self.servers.iter().position(|s| {
            along(wrap(a - self.seen_at(s.angle))) < s.w / 2.0 + 7.0
                && height > -6.0
                && height < s.h + 8.0
        })
    }
}

impl Scene for Planet {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn opening(&self) -> f64 {
        OPENING
    }

    fn busy(&self) -> bool {
        !self.at_rest()
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        let pen = env.pen(&mut self.surface);
        let w = self.surface.w;
        if let Some(panel) = html(&self.doc, "mind") {
            self.window = f64::from(panel.offset_top()) + OVERLAP;
        }
        self.scale = (self.window / VIEW_H).max((w / 1500.0).min(1.3));
        let half = w / 2.0 / self.scale;
        self.view = (half / RADIUS).min(1.0).asin().to_degrees().min(45.0);
        if tick.dt > 0.0 {
            self.advance(tick, half);
        }

        let _ = pen.c.translate(w / 2.0, self.window - VIEW_H * self.scale);
        let _ = pen.c.scale(self.scale, self.scale);
        self.draw(&pen, if self.calm { 1.0 } else { tick.t }, half);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_wrap_to_the_short_way_round() {
        assert_eq!(wrap(190.0), -170.0);
        assert_eq!(wrap(-190.0), 170.0);
        assert_eq!(wrap(720.0), 0.0);
    }

    #[test]
    fn the_top_of_the_planet_is_ground_level() {
        let (angle, height) = polar((0.0, TOP));
        assert!(angle.abs() < 1e-9 && height.abs() < 1e-9);
        assert!(polar((0.0, TOP - 50.0)).1 > 49.0);
    }
}
