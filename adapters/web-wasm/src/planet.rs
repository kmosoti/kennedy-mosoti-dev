//! The turning planet at the top of the home page. Visitors can spin it, poke
//! and plant servers, and throw the duck. The gardener looks after the rest.

use crate::pen::{
    Align, DUCK, Ink, Look, Mouth, Part, Pen, Surface, approach, dist, lerp, pick, rnd,
};
use crate::stage::{Env, Scene, Stage, all, cursor, html, listen, local, set_text};
use sim_kernel::gardener::{Gardener, Mood, Need, Senses};
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;
use web_sys::{Document, Event, HtmlElement, MouseEvent, PointerEvent, TouchEvent};

const RADIUS: f64 = 1250.0;
const TOP: f64 = 258.0;
const VIEW_H: f64 = 470.0;
/// Degrees per second when nobody is spinning it.
const IDLE_SPIN: f64 = -1.7;
const MOST_SERVERS: usize = 105;

const QUIPS: [&str; 7] = [
    "I run at 3% most days. Don't tell anyone.",
    "That tickles. Logging it.",
    "Have you tried turning yourself off and on again?",
    "They say I'm the cloud. I'm a box on a hill.",
    "Everything is fine. I checked twice.",
    "Please don't poke production.",
    "I dream in log files.",
];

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

struct Drag {
    duck: bool,
    start: (f64, f64),
    last: (f64, f64),
    moved: f64,
    time: f64,
}

pub struct Planet {
    surface: Surface,
    doc: Document,
    calm: bool,
    scale: f64,
    /// Degrees either side of the top that fit on screen.
    view: f64,
    spin: f64,
    spin_v: f64,
    pointer: Option<(f64, f64)>,
    drag: Option<Drag>,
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
    let el: HtmlElement = surface.canvas.clone().into();
    let planet = Rc::new(RefCell::new(Planet::new(surface, doc.clone(), calm)));
    planet.borrow().show_mood();

    let p = Rc::clone(&planet);
    // A finger on the duck throws it. Anywhere else still scrolls the page.
    listen(&el, "touchstart", move |e: TouchEvent| {
        if let Some(touch) = e.touches().get(0) {
            let p = p.borrow();
            let r = p.surface.canvas.get_bounding_client_rect();
            let at = (
                f64::from(touch.client_x()) - r.left(),
                f64::from(touch.client_y()) - r.top(),
            );
            if p.on_duck(p.to_scene(at)) {
                e.prevent_default();
            }
        }
    });
    let p = Rc::clone(&planet);
    listen(&el, "pointerdown", move |e: PointerEvent| {
        let mut p = p.borrow_mut();
        let _ = p.surface.canvas.set_pointer_capture(e.pointer_id());
        let at = p.locate(&e);
        p.press(at, e.time_stamp());
    });
    let p = Rc::clone(&planet);
    listen(&el, "pointermove", move |e: PointerEvent| {
        let mut p = p.borrow_mut();
        let at = p.locate(&e);
        p.pointer_to(at, e.time_stamp());
    });
    for (kind, tap) in [("pointerup", true), ("pointercancel", false)] {
        let p = Rc::clone(&planet);
        listen(&el, kind, move |e: PointerEvent| {
            p.borrow_mut().release(e.time_stamp(), tap);
        });
    }
    let p = Rc::clone(&planet);
    listen(&el, "pointerleave", move |_: Event| {
        let mut p = p.borrow_mut();
        if p.drag.is_none() {
            p.pointer = None;
        }
    });
    if let Some(btn) = html(doc, "btn-trouble") {
        let p = Rc::clone(&planet);
        listen(&btn, "click", move |_: MouseEvent| {
            let mut p = p.borrow_mut();
            p.cause_trouble();
            p.say("Oh no. Look what you've done. Help is coming.");
        });
    }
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
                v: (22.0, 6.0),
                turn: -0.2,
                turn_v: 0.05,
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
            (p.1 - self.surface.h) / self.scale + VIEW_H,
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

    fn press(&mut self, at: (f64, f64), time: f64) {
        let duck = self.on_duck(at);
        if duck {
            self.duck.v = (0.0, 0.0);
            self.say("The duck is listening.");
        }
        self.drag = Some(Drag {
            duck,
            start: at,
            last: at,
            moved: 0.0,
            time,
        });
    }

    fn pointer_to(&mut self, at: (f64, f64), time: f64) {
        self.pointer = Some(at);
        let Some(drag) = self.drag.as_mut() else {
            cursor(
                &self.surface.canvas,
                if self.on_duck(at) {
                    "grab"
                } else if self.server_under(at).is_some() {
                    "pointer"
                } else if polar(at).1 < 0.0 {
                    "ew-resize"
                } else {
                    "default"
                },
            );
            return;
        };
        let dt = (time - drag.time).max(8.0) / 1000.0;
        let (dx, dy) = (at.0 - drag.last.0, at.1 - drag.last.1);
        drag.moved += dx.hypot(dy);
        drag.last = at;
        drag.time = time;
        if drag.duck {
            let d = &mut self.duck;
            d.at = (d.at.0 + dx, d.at.1 + dy);
            d.v = (lerp(d.v.0, dx / dt, 0.4), lerp(d.v.1, dy / dt, 0.4));
        } else if drag.moved > 6.0 {
            let turn = (dx / RADIUS).to_degrees();
            self.spin += turn;
            self.spin_v = lerp(self.spin_v, turn / dt, 0.4);
        }
    }

    fn release(&mut self, time: f64, tap: bool) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let paused = time - drag.time > 90.0;
        if drag.duck {
            if paused {
                self.duck.v = (0.0, 0.0);
            }
            self.duck.turn_v = self.duck.v.0 * 0.004;
            self.say(if drag.moved > 8.0 {
                "Wheee. The duck remains calm."
            } else {
                "Tell the duck your problem out loud. It works more often than it should."
            });
        } else if drag.moved > 6.0 {
            if paused {
                self.spin_v = 0.0;
            }
        } else if tap {
            self.tap(drag.start);
        }
    }

    fn tap(&mut self, at: (f64, f64)) {
        if let Some(i) = self.server_under(at) {
            let s = &mut self.servers[i];
            s.lift_v = -420.0;
            s.lean_v = rnd(-150.0, 150.0);
            let line = s.need.map_or(QUIPS[pick(QUIPS.len())], Need::complaint);
            self.say(line);
            return;
        }
        let (a, height) = polar(at);
        if height >= 4.0 {
            return;
        }
        let crowded = self
            .servers
            .iter()
            .any(|s| wrap(self.seen_at(s.angle) - a).abs() < 2.6);
        if crowded {
            self.say("A bit close to the neighbors. Servers like personal space.");
        } else if self.servers.len() >= MOST_SERVERS {
            self.say("The planet is full. This is called capacity planning.");
        } else {
            let size = if self.calm { 1.0 } else { 0.0 };
            let (w, h) = (rnd(42.0, 60.0), rnd(44.0, 110.0));
            self.servers.push(Server::new(a - self.spin, w, h, size));
            self.say("A new server sprouts. It has already asked for more memory.");
        }
    }

    fn cause_trouble(&mut self) {
        let nearby: Vec<_> = (0..self.servers.len())
            .filter(|&i| {
                let s = &self.servers[i];
                s.need.is_none() && (self.seen_at(s.angle) - 3.0).abs() < self.view * 0.75
            })
            .collect();
        if !nearby.is_empty() {
            let s = &mut self.servers[nearby[pick(nearby.len())]];
            s.need = Some(Need::ALL[pick(Need::ALL.len())]);
            s.lean_v = 120.0;
        }
    }

    /// The closest server in view that needs help.
    fn nearest_trouble(&self) -> Option<usize> {
        let away = |i: &usize| wrap(self.servers[*i].angle - self.angle).abs();
        (0..self.servers.len())
            .filter(|&i| {
                let s = &self.servers[i];
                s.need.is_some() && self.seen_at(s.angle).abs() < self.view + 4.0
            })
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Walks towards an angle and says whether it is there yet.
    fn walk(&mut self, to: f64, speed: f64, dt: f64) -> bool {
        let gap = wrap(to - self.angle);
        let most = if self.calm { 360.0 } else { speed * dt };
        let step = gap.clamp(-most, most);
        if gap.abs() > 0.05 {
            self.facing = gap.signum();
            self.stride += step.abs() * 2.3;
        }
        self.angle += step;
        gap.abs() < 0.3
    }

    fn think(&mut self, dt: f64, t: f64) {
        let trouble = self.nearest_trouble();
        let mut arrived = false;
        match (self.mind.mood, self.target) {
            (Mood::Wander, _) => {
                let ahead = -self.spin - 2.0 + (t / 2.6).sin() * 5.0;
                self.walk(ahead, 4.2, dt);
            }
            (Mood::Notice, Some(i)) => {
                self.facing = if wrap(self.servers[i].angle - self.angle) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
            }
            (Mood::Hurry, Some(i)) => {
                let s = &self.servers[i];
                let (angle, w) = (s.angle, s.w);
                let side = if wrap(self.angle - angle) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let beside = angle + side * ((w / 2.0 + 52.0) / RADIUS).to_degrees();
                arrived = self.walk(beside, 11.0, dt);
                if arrived {
                    self.facing = -side;
                }
            }
            _ => {}
        }

        // Keep it within reach of the screen, and in plain sight when dizzy.
        let seen = self.seen_at(self.angle);
        let reach = if self.mind.mood == Mood::Dizzy {
            self.view * 0.6
        } else {
            self.view + 6.0
        };
        if seen.abs() > reach {
            self.angle = -self.spin + seen.signum() * reach;
        }

        let senses = Senses {
            trouble: trouble.is_some(),
            target_waiting: self.target.is_some_and(|i| self.servers[i].need.is_some()),
            arrived,
            drifting_off: seen.abs() > self.view * 0.7,
            spinning_fast: self.spin_v.abs() > 38.0,
            settled: self.spin_v.abs() < 14.0,
            calm: self.calm,
        };
        if let Some(mood) = self.mind.step((dt * 1000.0).round() as u32, senses) {
            match mood {
                Mood::Notice => self.target = trouble,
                Mood::Celebrate => {
                    if let Some(i) = self.target.take() {
                        let s = &mut self.servers[i];
                        s.need = None;
                        s.joy = 1.0;
                        s.lift_v = -300.0;
                    }
                }
                Mood::Wander | Mood::Nap | Mood::Dizzy => self.target = None,
                Mood::Hurry | Mood::Help => {}
            }
            self.show_mood();
        }

        if !self.calm {
            self.next_trouble -= dt;
            if self.next_trouble < 0.0 && self.mind.mood != Mood::Nap {
                self.next_trouble = rnd(7.0, 12.0);
                if trouble.is_none() {
                    self.cause_trouble();
                }
            }
        }
    }

    fn move_servers(&mut self, dt: f64) {
        let sway = (self.spin_v - IDLE_SPIN).clamp(-60.0, 60.0) * 0.22;
        for s in &mut self.servers {
            s.size = lerp(s.size, 1.0, approach(6.0, dt));
            s.joy = (s.joy - dt * 0.6).max(0.0);
            if self.calm {
                continue;
            }
            s.lift_v += 1500.0 * dt;
            s.lift += s.lift_v * dt;
            if s.lift > 0.0 {
                s.lift = 0.0;
                s.lift_v = if s.lift_v > 140.0 {
                    -s.lift_v * 0.35
                } else {
                    0.0
                };
            }
            s.lean_v += (-90.0 * (s.lean + sway) - 7.0 * s.lean_v) * dt;
            s.lean = (s.lean + s.lean_v * dt).clamp(-35.0, 35.0);
        }
    }

    fn move_duck(&mut self, dt: f64, t: f64, half: f64) {
        if self.calm || self.drag.as_ref().is_some_and(|d| d.duck) {
            return;
        }
        let ceiling = VIEW_H - self.surface.h / self.scale + 58.0;
        let d = &mut self.duck;
        d.at = (d.at.0 + d.v.0 * dt, d.at.1 + d.v.1 * dt);
        d.turn += d.turn_v * dt;
        let speed = d.v.0.hypot(d.v.1);
        if speed > 45.0 {
            let drag = (-0.7 * dt).exp();
            d.v = (d.v.0 * drag, d.v.1 * drag);
        } else if speed < 16.0 {
            d.v = (d.v.0 + rnd(-4.0, 4.0), d.v.1 + rnd(-3.0, 3.0));
        }
        let level = (t * 0.4).sin() * 0.06 - d.turn.sin() * 0.3;
        d.turn_v = lerp(d.turn_v, level, approach(0.8, dt));

        let side = (half - 58.0).max(0.0);
        if d.at.0.abs() > side {
            d.at.0 = side.copysign(d.at.0);
            d.v.0 = d.v.0.abs().copysign(-d.at.0);
        }
        if d.at.1 < ceiling {
            d.at.1 = ceiling;
            d.v.1 = d.v.1.abs() * 0.9;
        }
        let (a, height) = polar(d.at);
        if height < 150.0 && speed < 60.0 {
            d.v.1 -= 40.0 * dt;
        }
        if height < 54.0 {
            let (nx, ny) = (a.to_radians().sin(), -a.to_radians().cos());
            let into = d.v.0 * nx + d.v.1 * ny;
            if into < 0.0 {
                d.v = (d.v.0 - 1.8 * into * nx, d.v.1 - 1.8 * into * ny);
            }
            let out = 54.0 - height;
            d.at = (d.at.0 + nx * out, d.at.1 + ny * out);
        }
        if d.v.0.hypot(d.v.1) > 130.0 {
            let spin = self.spin;
            let bumped = self.servers.iter_mut().find(|s| {
                along(wrap(a - s.angle - spin)) < s.w / 2.0 + 44.0 && height < s.h + 46.0
            });
            if let Some(s) = bumped {
                s.lean_v += d.v.0.clamp(-700.0, 700.0) * 0.5;
                s.lift_v = -170.0;
                d.v.1 = -d.v.1.abs() * 0.7 - 70.0;
                self.say("Bonk. The server has filed a report about a duck.");
            }
        }
    }

    fn draw(&self, pen: &Pen, t: f64, half: f64) {
        let core = TOP + RADIUS;
        for &(a, r, depth) in &self.stars {
            let turn = (wrap(a + self.spin * (0.25 + depth * 0.12)) * 1.1).to_radians();
            let x = turn.sin() * (RADIUS + r);
            let y = core - turn.cos() * (RADIUS + r);
            if x.abs() < half + 20.0 {
                pen.alpha(if self.calm {
                    1.0
                } else {
                    0.55 + 0.45 * (t * 1.3 + a).sin()
                });
                pen.line(&[(x - 6.0, y), (x + 6.0, y)], Ink::Text, 3.0);
                pen.line(&[(x, y - 6.0), (x, y + 6.0)], Ink::Text, 3.0);
            }
        }
        pen.alpha(1.0);
        let across = half * 2.0 + 240.0;
        let moon = (self.spin * 4.0 + half * 0.62).rem_euclid(across) - half - 120.0;
        pen.at(moon, 58.0 + (t * 0.5).sin() * 6.0, 0.8, 0.0, || {
            pen.art(&MOON);
        });

        pen.ring(0.0, core, RADIUS, Ink::Bg);
        for i in 0..40 {
            let a = self.seen_at(f64::from(i) * 9.0);
            if a.abs() < self.view + 3.0 {
                pen.at(0.0, core, 1.0, a.to_radians(), || {
                    let y = -RADIUS;
                    if i % 3 == 0 {
                        let pebble = [(-20.0, y + 62.0), (-6.0, y + 70.0), (12.0, y + 62.0)];
                        pen.line(&pebble, Ink::Line, 3.0);
                    } else {
                        pen.line(&[(-14.0, y + 34.0), (10.0, y + 34.0)], Ink::Line, 3.0);
                    }
                });
            }
        }
        for (i, s) in self.servers.iter().enumerate() {
            let a = self.seen_at(s.angle);
            if a.abs() < self.view + 3.0 {
                self.draw_server(pen, i, s, a.to_radians(), t);
            }
        }
        let a = self.seen_at(self.angle).to_radians();
        pen.at(0.0, core, 1.0, a, || {
            pen.at(0.0, -RADIUS + 3.0, 1.0, 0.0, || self.draw_gardener(pen, t));
        });
        pen.at(self.duck.at.0, self.duck.at.1, 0.92, self.duck.turn, || {
            pen.art(DUCK);
        });
    }

    fn draw_server(&self, pen: &Pen, i: usize, s: &Server, a: f64, t: f64) {
        let core = TOP + RADIUS;
        let face = (a.sin() * (RADIUS + s.h), core - a.cos() * (RADIUS + s.h));
        let gaze = self.pointer.map_or((0.0, 0.0), |p| {
            let far = dist(p, face).max(1.0);
            let reach = (far / 60.0).min(1.0) * 3.4 / far;
            ((p.0 - face.0) * reach, (p.1 - face.1) * reach * 0.6)
        });
        let look = Look {
            mouth: if s.need.is_some() {
                Mouth::Sad
            } else {
                Mouth::Happy
            },
            gaze,
            lamp: if s.need.is_some() {
                Ink::Bad
            } else {
                Ink::Good
            },
            t,
            seed: s.seed,
        };
        pen.at(0.0, core, 1.0, a, || {
            let lean = s.lean.to_radians();
            pen.at(0.0, -RADIUS + 3.0 + s.lift, s.size.max(0.01), lean, || {
                pen.server(s.w, s.h, look);
                if s.need == Some(Need::Unplugged) {
                    pen.at(-s.w / 2.0, 0.0, 1.0, 0.0, || pen.art(&LOOSE_CABLE));
                }
                let helping = self.mind.mood == Mood::Help && self.target == Some(i);
                if let Some(need) = s.need
                    && !helping
                {
                    let bob = if self.calm {
                        0.0
                    } else {
                        (t * 4.0).sin() * 3.0
                    };
                    pen.ring(0.0, -s.h - 30.0 + bob, 20.0, Ink::Bg);
                    pen.at(0.0, -s.h - 30.0 + bob, 0.9, 0.0, || {
                        pen.art(match need {
                            Need::Thirsty => &DROP,
                            Need::Hot => &FLAME,
                            Need::Unplugged => &PLUG,
                            Need::Lonely => &HEART,
                        });
                    });
                }
                if s.joy > 0.0 {
                    pen.alpha(s.joy);
                    for n in 0..6 {
                        let (sin, cos) = (f64::from(n) / 6.0 * TAU).sin_cos();
                        let r = (1.0 - s.joy) * 46.0;
                        pen.ring(cos * r, -s.h / 2.0 + sin * r * 1.1, 4.0, Ink::Duck);
                    }
                    pen.alpha(1.0);
                }
            });
        });
    }

    fn draw_gardener(&self, pen: &Pen, t: f64) {
        let mood = self.mind.mood;
        let moving = !self.calm;
        let since = f64::from(self.mind.in_mood_ms) / 1000.0;
        let walking = moving && matches!(mood, Mood::Wander | Mood::Hurry);
        let swing = if walking {
            self.stride.sin() * 0.4
        } else {
            0.0
        };
        let hop = match mood {
            Mood::Celebrate if moving => -(since * 8.0).sin().abs() * 16.0,
            _ if walking => -self.stride.sin().abs() * 3.0,
            _ => 0.0,
        };
        let tilt = match mood {
            Mood::Dizzy if moving => (t * 9.0).sin() * 0.16,
            Mood::Nap => 0.12,
            _ => 0.0,
        };
        let need = self
            .target
            .filter(|_| mood == Mood::Help)
            .and_then(|i| self.servers[i].need);

        let c = &pen.c;
        c.save();
        if self.facing < 0.0 {
            pen.flip();
        }
        let _ = c.rotate(tilt);
        let _ = c.translate(0.0, hop);
        for side in [-1.0, 1.0] {
            pen.at(side * 9.0, -26.0, 1.0, -side * swing, || {
                pen.boxed(-5.5, 0.0, 11.0, 25.0, 2.0, Ink::Bg);
            });
        }
        pen.boxed(-25.0, -68.0, 50.0, 44.0, 7.0, Ink::Bg);
        pen.ring(0.0, -86.0, 24.0, Ink::Bg);
        pen.boxed(-10.0, -95.0, 28.0, 18.0, 6.0, Ink::Coral);
        if mood == Mood::Nap {
            pen.line(&[(0.0, -86.0), (10.0, -86.0)], Ink::Night, 3.0);
        } else {
            pen.line(&[(10.0, -90.0), (14.0, -90.0)], Ink::Paper, 3.0);
        }

        let arm = match (mood, need) {
            (_, Some(_)) => -0.18 + if moving { (t * 9.0).sin() * 0.1 } else { 0.0 },
            (Mood::Celebrate, _) => -1.1,
            (Mood::Notice, _) => -0.5,
            _ => 0.15,
        };
        pen.at(14.0, -54.0, 1.0, arm, || {
            pen.boxed(0.0, -5.0, 28.0, 11.0, 5.0, Ink::Bg);
            match need {
                Some(Need::Hot) => pen.art(&FAN),
                Some(Need::Unplugged) => pen.art(&HELD_PLUG),
                Some(Need::Lonely) => {}
                Some(Need::Thirsty) | None => pen.art(&WATERING_CAN),
            }
        });
        let cycle = |rate: f64, shift: f64| {
            if moving {
                (t * rate + shift).fract()
            } else {
                shift
            }
        };
        match need {
            Some(Need::Thirsty) => {
                for i in 0..5 {
                    let p = cycle(1.8, f64::from(i) / 5.0);
                    let x = 78.0 + p * 12.0 + f64::from(i % 2) * 5.0;
                    let y = -60.0 + p * 40.0;
                    pen.alpha(1.0 - p * 0.6);
                    pen.line(&[(x, y), (x + 2.0, y + 8.0)], Ink::Busy, 3.0);
                }
            }
            Some(Need::Hot) => {
                for i in 0..3 {
                    let p = cycle(1.5, f64::from(i) / 3.0);
                    let (x, y) = (84.0 + p * 18.0, -66.0 + f64::from(i) * 12.0);
                    pen.alpha(1.0 - p);
                    pen.line(&[(x, y), (x + 12.0, y)], Ink::Busy, 3.0);
                }
            }
            Some(Need::Lonely) => {
                let p = cycle(0.8, 0.2);
                pen.alpha(1.0 - p);
                pen.at(48.0, -96.0 - p * 30.0, 0.8, 0.0, || pen.art(&HEART));
            }
            _ => {}
        }
        pen.alpha(1.0);
        if mood == Mood::Dizzy {
            for i in 0..3 {
                let (sin, cos) = (t * 6.0 + f64::from(i) * 2.1).sin_cos();
                pen.ring(cos * 24.0, -116.0 + sin * 6.0, 4.0, Ink::Duck);
            }
        }
        // Letters would read backwards while it faces left.
        let upright = |x: f64, y: f64, s: &str, size: f64| {
            pen.at(x, y, 1.0, 0.0, || {
                if self.facing < 0.0 {
                    pen.flip();
                }
                pen.text(s, 0.0, 0.0, size, 900, Ink::Text, Align::Center);
            });
        };
        match mood {
            Mood::Notice => upright(0.0, -122.0, "!", 34.0),
            Mood::Nap => {
                for i in 0..3 {
                    let p = cycle(0.35, f64::from(i) / 3.0);
                    pen.alpha(1.0 - p);
                    upright(24.0 + p * 18.0, -104.0 - p * 34.0, "z", 20.0);
                }
                pen.alpha(1.0);
            }
            _ => {}
        }
        c.restore();
    }
}

impl Scene for Planet {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn frame(&mut self, env: &Env, dt: f64, t: f64) {
        let pen = env.pen(&mut self.surface);
        let (w, h) = (self.surface.w, self.surface.h);
        self.scale = (h / VIEW_H).max(w / 1500.0);
        let half = w / 2.0 / self.scale;
        self.view = (half / RADIUS).min(1.0).asin().to_degrees().min(45.0);
        if self.drag.is_none() {
            let idle = if self.calm { 0.0 } else { IDLE_SPIN };
            self.spin_v = lerp(self.spin_v, idle, approach(0.9, dt));
            self.spin += self.spin_v * dt;
        }
        self.think(dt, t);
        self.move_servers(dt);
        self.move_duck(dt, t, half);

        let _ = pen.c.translate(w / 2.0, h - VIEW_H * self.scale);
        let _ = pen.c.scale(self.scale, self.scale);
        let still = if self.calm { 1.0 } else { t };
        self.draw(&pen, still, half);
    }
}

const MOON: [Part; 2] = [
    Part::Fill(Ink::Coral, "M40 0A40 40 0 1 1 39.9 -1Z"),
    Part::Line(
        "M-39 -10C-88 8 -84 30 -20 20C44 10 92 -18 78 -30C70 -36 54 -32 37 -20M-14 -20h10M8 8h12",
    ),
];
const LOOSE_CABLE: [Part; 2] = [
    Part::Line("M0 -10q-16 2 -18 12"),
    Part::Fill(Ink::Bg, "M-26 -2h14v10h-14Z"),
];
const DROP: [Part; 1] = [Part::Fill(
    Ink::Busy,
    "M0 -13C9 -2 10 3 7 8A9 9 0 0 1 -7 8C-10 3 -9 -2 0 -13Z",
)];
const FLAME: [Part; 1] = [Part::Fill(
    Ink::Coral,
    "M0 -14C10 -4 12 4 7 10A10 10 0 0 1 -7 10C-12 3 -5 0 -5 -6C-1 -5 0 -9 0 -14Z",
)];
const PLUG: [Part; 1] = [Part::Fill(
    Ink::Duck,
    "M-7 -9h14v12h-14ZM-4 -9v-5M4 -9v-5M0 3v9",
)];
const HEART: [Part; 1] = [Part::Fill(
    Ink::Coral,
    "M0 11C-20 -3 -11 -15 0 -6C11 -15 20 -3 0 11Z",
)];
const FAN: [Part; 1] = [Part::Fill(Ink::Coral, "M30 0L60 -26A34 34 0 0 1 60 26Z")];
const HELD_PLUG: [Part; 1] = [Part::Fill(Ink::Coral, "M30 -8h18v16h-18ZM48 -4h9M48 4h9")];
const WATERING_CAN: [Part; 1] = [Part::Fill(
    Ink::Coral,
    "M26 2h22v22h-22ZM48 14l16 -13M30 2a8 8 0 0 1 14 0",
)];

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
