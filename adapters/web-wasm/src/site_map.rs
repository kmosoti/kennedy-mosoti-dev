//! The animated map of the server behind this site.

use crate::pen::{Align, Ink, Look, Mouth, Part as Shape, Pen, Surface, dist, ease, lerp, rnd};
use crate::stage::{Env, Scene, Stage, cursor, html, listen, local, on_click_within};
use crate::{cards::rich, stage::set_text};
use sim_kernel::edge::Part;
use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
use web_sys::{Document, Event, HtmlElement, MouseEvent};

const LINKS: [(Part, Part); 6] = [
    (Part::You, Part::Door),
    (Part::Snoop, Part::Door),
    (Part::Door, Part::Site),
    (Part::Site, Part::Recorder),
    (Part::Gardener, Part::Site),
    (Part::Undo, Part::Site),
];

/// What happens when something finishes its trip along a wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trip {
    Knock,
    Request,
    Answer,
    Note,
    Snoop,
    Rejected,
    Repair,
    Undo,
}

struct Packet {
    from: Part,
    to: Part,
    trip: Trip,
    ink: Ink,
    sway: f64,
    p: f64,
    speed: f64,
}

pub struct SiteMap {
    surface: Surface,
    doc: Document,
    packets: Vec<Packet>,
    glow: [f64; 7],
    hover: Option<Part>,
    unplugged: bool,
    crowd: u32,
    crowd_wait: f64,
    leaning: bool,
    unwell: bool,
    /// Something to send once this many seconds have passed.
    pending: Option<(f64, Trip)>,
    refused: f64,
    whirl: f64,
    said: &'static str,
}

pub fn wire(stage: &mut Stage, doc: &Document) {
    let (Some(surface), Some(buttons)) = (Surface::by_id(doc, "map"), html(doc, "map-actions"))
    else {
        return;
    };
    let el: HtmlElement = surface.canvas.clone().into();
    let scene = Rc::new(RefCell::new(SiteMap {
        surface,
        doc: doc.clone(),
        packets: Vec::new(),
        glow: [0.0; 7],
        hover: None,
        unplugged: false,
        crowd: 0,
        crowd_wait: 0.0,
        leaning: false,
        unwell: false,
        pending: None,
        refused: 0.0,
        whirl: 0.0,
        said: "",
    }));
    let s = Rc::clone(&scene);
    on_click_within(&buttons, "[data-act]", move |btn| {
        let act = btn.get_attribute("data-act").unwrap_or_default();
        s.borrow_mut().act(&act);
    });
    let s = Rc::clone(&scene);
    listen(&el, "pointermove", move |e: MouseEvent| {
        let mut s = s.borrow_mut();
        s.hover = s.under(local(&s.surface.canvas, &e));
        let shape = if s.hover.is_some() {
            "pointer"
        } else {
            "default"
        };
        cursor(&s.surface.canvas, shape);
    });
    let s = Rc::clone(&scene);
    listen(&el, "pointerleave", move |_: Event| {
        s.borrow_mut().hover = None;
    });
    let s = Rc::clone(&scene);
    listen(&el, "click", move |e: MouseEvent| {
        let mut s = s.borrow_mut();
        if let Some(part) = s.under(local(&s.surface.canvas, &e)) {
            s.light_up(part);
            s.say(part.explain());
        }
    });
    stage.add(scene);
}

impl SiteMap {
    fn small(&self) -> bool {
        self.surface.w < 640.0
    }

    fn place(&self, part: Part) -> (f64, f64) {
        let (x, y) = match (part, self.small()) {
            (Part::You, false) => (0.1, 0.3),
            (Part::Snoop, false) => (0.1, 0.78),
            (Part::Door, false) => (0.35, 0.3),
            (Part::Site, false) => (0.62, 0.3),
            (Part::Recorder, false) => (0.89, 0.3),
            (Part::Gardener, false) => (0.62, 0.78),
            (Part::Undo, false) => (0.89, 0.78),
            (Part::You, true) => (0.12, 0.13),
            (Part::Snoop, true) => (0.12, 0.68),
            (Part::Door, true) => (0.5, 0.2),
            (Part::Site, true) => (0.5, 0.52),
            (Part::Recorder, true) => (0.86, 0.52),
            (Part::Gardener, true) => (0.5, 0.84),
            (Part::Undo, true) => (0.85, 0.84),
        };
        (x * self.surface.w, y * self.surface.h)
    }

    fn under(&self, p: (f64, f64)) -> Option<Part> {
        Part::ALL
            .into_iter()
            .find(|part| dist(p, self.place(*part)) < 56.0)
    }

    fn light_up(&mut self, part: Part) {
        self.glow[part as usize] = 1.0;
    }

    fn say(&mut self, text: &'static str) {
        if self.said != text {
            self.said = text;
            if let Some(el) = html(&self.doc, "map-news") {
                el.set_inner_html(&rich(text, None));
            }
        }
    }

    fn send(&mut self, from: Part, to: Part, trip: Trip, ink: Ink, sway: f64, speed: f64) {
        self.packets.push(Packet {
            from,
            to,
            trip,
            ink,
            sway,
            p: 0.0,
            speed,
        });
    }

    fn visit(&mut self, sway: f64) {
        self.send(Part::You, Part::Door, Trip::Knock, Ink::Busy, sway, 1.7);
    }

    fn act(&mut self, act: &str) {
        let busy = self.leaning || self.unwell;
        match act {
            "visit" => {
                self.say("Knock knock.");
                self.visit(0.0);
            }
            "crowd" => {
                self.say("A crowd. Everyone has heard about the duck.");
                self.crowd += 120;
            }
            "snoop" => {
                self.say("A snoop asks for the secret passwords file.");
                self.send(Part::Snoop, Part::Door, Trip::Snoop, Ink::Bad, 0.0, 1.7);
            }
            "drift" if !busy => {
                self.leaning = true;
                self.pending = Some((1.8, Trip::Repair));
                self.say("Someone changed a setting on the server by hand. It's leaning.");
            }
            "bad" if !busy => {
                self.unwell = true;
                self.light_up(Part::Site);
                self.pending = Some((1.8, Trip::Undo));
                self.say("A bad update goes out. The site feels unwell.");
            }
            "plug" => {
                self.unplugged = !self.unplugged;
                if let Some(btn) = html(&self.doc, "btn-plug") {
                    set_text(
                        &btn,
                        if self.unplugged {
                            "Plug the recorder back in"
                        } else {
                            "Unplug the recorder"
                        },
                    );
                }
                self.say(if self.unplugged {
                    "The recorder has stopped listening. In the 3am story, that froze everything. Send some visits and see."
                } else {
                    "The recorder is back, and has no idea what it missed."
                });
            }
            _ => {}
        }
    }

    fn arrived(&mut self, p: Packet) {
        match p.trip {
            Trip::Knock => self.send(
                Part::Door,
                Part::Site,
                Trip::Request,
                Ink::Busy,
                p.sway,
                1.7,
            ),
            Trip::Request => {
                self.send(Part::Site, Part::You, Trip::Answer, Ink::Good, p.sway, 1.35);
                if !self.unplugged {
                    self.send(
                        Part::Site,
                        Part::Recorder,
                        Trip::Note,
                        Ink::Coral,
                        p.sway,
                        1.7,
                    );
                }
            }
            Trip::Answer => {
                self.light_up(Part::You);
                if self.crowd == 0 && self.packets.len() < 3 {
                    self.say(if self.unplugged {
                        "You still got your page. The site skipped the note, and didn't wait for a recorder that wasn't listening."
                    } else {
                        "There and back. A note about it went in the recorder."
                    });
                }
            }
            Trip::Note => self.light_up(Part::Recorder),
            Trip::Snoop => {
                self.light_up(Part::Door);
                self.refused = 1.0;
                self.say("Turned away at the front door. The site never even heard it.");
                self.send(Part::Door, Part::Snoop, Trip::Rejected, Ink::Bad, 0.0, 2.7);
            }
            Trip::Rejected => {}
            Trip::Repair => {
                self.leaning = false;
                self.light_up(Part::Site);
                self.say("Put back exactly how it should be. Nobody was woken up.");
            }
            Trip::Undo => {
                self.unwell = false;
                self.light_up(Part::Site);
                self.say("Back to the last version that worked, all by itself.");
            }
        }
    }

    fn step(&mut self, dt: f64, calm: bool) {
        self.crowd_wait += dt;
        while self.crowd > 0 && self.crowd_wait > 0.018 {
            self.crowd_wait -= 0.018;
            self.crowd -= 1;
            self.visit(rnd(-1.0, 1.0));
        }
        if self.crowd == 0 {
            self.crowd_wait = 0.0;
        }
        if let Some((left, trip)) = self.pending {
            if left > 0.0 && !calm {
                self.pending = Some((left - dt, trip));
            } else {
                self.pending = None;
                if trip == Trip::Repair {
                    self.say("The gardener comes round every 15 minutes, and compares the server with the plan.");
                    self.send(Part::Gardener, Part::Site, trip, Ink::Duck, 0.0, 1.0);
                } else {
                    self.say("It has two minutes to look healthy again. It doesn't.");
                    self.whirl = 1.0;
                    self.send(Part::Undo, Part::Site, trip, Ink::Duck, 0.0, 1.0);
                }
            }
        }
        for p in &mut self.packets {
            p.p += dt * p.speed;
        }
        let (done, going) = std::mem::take(&mut self.packets)
            .into_iter()
            .partition(|p: &Packet| p.p >= 1.0);
        self.packets = going;
        for p in done {
            self.arrived(p);
        }
        for glow in &mut self.glow {
            *glow = (*glow - dt * 2.5).max(0.0);
        }
        self.refused = (self.refused - dt * 0.8).max(0.0);
        self.whirl = (self.whirl - dt * 0.5).max(0.0);
    }

    /// Answers arch over the front door. Everything else goes straight.
    fn route(&self, from: Part, to: Part, sway: f64, p: f64) -> (f64, f64) {
        let (a, b) = (self.place(from), self.place(to));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(1.0);
        let mut bend = sway * 9.0;
        if (from, to) == (Part::Site, Part::You) {
            bend += if self.small() {
                -0.3 * self.surface.w
            } else {
                0.27 * self.surface.h
            };
        }
        let out = (PI * p).sin() * bend / long;
        (lerp(a.0, b.0, p) - dy * out, lerp(a.1, b.1, p) + dx * out)
    }

    fn draw(&self, pen: &Pen, calm: bool, t: f64) {
        let (w, h) = (self.surface.w, self.surface.h);
        let small = self.small();
        let size = if small {
            0.72
        } else {
            (w / 1000.0 + 0.12).min(1.0)
        };
        if small {
            pen.panel(w * 0.27, h * 0.05, w * 0.715, h * 0.9, 22.0, Ink::Panel);
        } else {
            pen.panel(w * 0.255, h * 0.04, w * 0.735, h * 0.93, 22.0, Ink::Panel);
        }
        let (rx, ry, rw, rh) = if small {
            (w * 0.31, h * 0.42, w * 0.655, h * 0.2)
        } else {
            (w * 0.505, h * 0.075, w * 0.475, h * 0.455)
        };
        pen.dashes(8.0, 9.0);
        pen.trace_box(rx, ry, rw, rh, [18.0; 4]);
        pen.stroke(Ink::Muted, 2.0);
        pen.c.stroke();
        if !small {
            let note = "Sealed room, no internet";
            let (x, y) = (rx + rw - 18.0, ry + 24.0);
            pen.text(note, x, y, 15.0, 400, Ink::Muted, Align::Right);
        }
        pen.dashes(2.0, 8.0);
        for (a, b) in LINKS {
            let cut = self.unplugged && b == Part::Recorder;
            let ink = if cut { Ink::Bad } else { Ink::Muted };
            pen.line(&[self.place(a), self.place(b)], ink, 2.0);
        }
        let back: Vec<_> = (0..=20)
            .map(|i| self.route(Part::Site, Part::You, 0.0, f64::from(i) / 20.0))
            .collect();
        pen.line(&back, Ink::Muted, 2.0);
        pen.no_dashes();

        for p in &self.packets {
            let (x, y) = self.route(p.from, p.to, p.sway, ease(p.p));
            pen.ring(x, y, if small { 6.0 } else { 8.0 }, p.ink);
        }

        for part in Part::ALL {
            let (x, y) = self.place(part);
            let grow = 1.0
                + self.glow[part as usize] * 0.12
                + if self.hover == Some(part) { 0.07 } else { 0.0 };
            let lean = match part {
                Part::Site if self.leaning => 0.2,
                Part::Recorder if self.unplugged => 0.16,
                _ => 0.0,
            };
            let bob = if calm { 0.0 } else { (t * 1.5 + x).sin() * 2.0 };
            pen.at(x, y + bob, size * grow, lean, || {
                self.draw_part(pen, part, t)
            });

            let fs = if small { 14.0 } else { 17.0 };
            let ly = y + if small { 38.0 } else { 54.0 } * size.max(0.8) + 6.0;
            pen.font(fs, 700);
            let lw = pen.width_of(part.label()) + 10.0;
            let outside = matches!(part, Part::You | Part::Snoop);
            let back = if outside { Ink::Bg } else { Ink::Panel };
            pen.panel(x - lw / 2.0, ly - fs, lw, fs + 6.0, 0.0, back);
            pen.text(part.label(), x, ly, fs, 700, Ink::Text, Align::Center);
        }
    }

    fn draw_part(&self, pen: &Pen, part: Part, t: f64) {
        match part {
            Part::You => pen.art(&LAPTOP),
            Part::Snoop => pen.art(&SNOOP),
            Part::Door => {
                pen.art(&[Shape::Fill(Ink::Bg, "M-32 22V-26A32 32 0 0 1 32 -26V22Z")]);
                let letting_in = self.packets.iter().any(|p| p.trip == Trip::Request);
                pen.c.save();
                let _ = pen.c.translate(-22.0, 0.0);
                if letting_in && self.refused == 0.0 {
                    let _ = pen.c.scale(0.35, 1.0);
                }
                pen.art(&[Shape::Fill(Ink::Coral, "M0 22V-24A22 22 0 0 1 44 -24V22Z")]);
                pen.dot(35.0, 0.0, 3.5, Ink::Text);
                pen.c.restore();
                if self.refused > 0.0 {
                    pen.text("No.", 0.0, -68.0, 26.0, 900, Ink::Bad, Align::Center);
                }
            }
            Part::Site => pen.at(0.0, 26.0, 1.0, 0.0, || {
                let look = Look {
                    mouth: match (self.unwell, self.leaning) {
                        (true, _) => Mouth::Sad,
                        (_, true) => Mouth::Oh,
                        _ => Mouth::Happy,
                    },
                    lamp: if self.unwell { Ink::Bad } else { Ink::Good },
                    t,
                    ..Look::default()
                };
                pen.server(56.0, 84.0, look);
            }),
            Part::Recorder => pen.art(&NOTEBOOK),
            Part::Gardener => pen.art(&HELMET),
            Part::Undo => pen.at(0.0, 0.0, 1.0, -self.whirl * TAU * 2.0, || {
                pen.art(&UNDO);
            }),
        }
    }
}

impl Scene for SiteMap {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn frame(&mut self, env: &Env, dt: f64, t: f64) {
        self.step(if env.calm { dt * 12.0 } else { dt }, env.calm);
        let pen = env.pen(&mut self.surface);
        self.draw(&pen, env.calm, t);
    }
}

const LAPTOP: [Shape; 3] = [
    Shape::Fill(
        Ink::Bg,
        "M-38 -44h76a6 6 0 0 1 6 6v44h-88v-44a6 6 0 0 1 6 -6ZM-54 6h108l-6 14h-96Z",
    ),
    Shape::Solid("M-16 -22a3 3 0 1 0 6 0a3 3 0 1 0 -6 0ZM10 -22a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    Shape::Line("M-10 -12q10 9 20 0"),
];
const SNOOP: [Shape; 3] = [
    Shape::Fill(
        Ink::Text,
        "M-30 20C-34 -10 -24 -44 0 -44C24 -44 34 -10 30 20Z",
    ),
    Shape::Fill(Ink::Bg, "M-18 -22h36v14h-36Z"),
    Shape::Solid("M-11 -15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0ZM5 -15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
];
const NOTEBOOK: [Shape; 3] = [
    Shape::Fill(Ink::Bg, "M-34 -44h58a6 6 0 0 1 6 6v54a6 6 0 0 1 -6 6h-58Z"),
    Shape::Fill(Ink::Duck, "M-34 -44h13v66h-13Z"),
    Shape::Line("M-9 -24h26M-9 -10h26M-9 4h15M-40 -30h12M-40 -10h12M-40 10h12"),
];
const HELMET: [Shape; 3] = [
    Shape::Fill(
        Ink::Bg,
        "M-24 -14h48a6 6 0 0 1 6 6v28h-60v-28a6 6 0 0 1 6 -6Z",
    ),
    Shape::Fill(Ink::Bg, "M22 -34A22 22 0 1 1 21.9 -35Z"),
    Shape::Fill(
        Ink::Coral,
        "M-10 -42h24a5 5 0 0 1 5 5v5a5 5 0 0 1 -5 5h-24Z",
    ),
];
const UNDO: [Shape; 2] = [
    Shape::Fill(Ink::Bg, "M36 -10A36 32 0 1 1 35.9 -11Z"),
    Shape::Line("M-14 -14H8a11 11 0 0 1 0 22H-8M-14 -14l9 -9M-14 -14l9 9"),
];
