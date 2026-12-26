//! The animated map of the server behind this site.

mod draw;

use crate::cards::rich;
use crate::pen::{Ink, Surface, dist, rnd};
use crate::stage::{
    Env, Scene, Stage, Tick, cursor, html, listen, local, on_click_within, set_text,
};
use sim_kernel::edge::Part;
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Document, Event, HtmlElement, MouseEvent};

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

impl Trip {
    fn ink(self) -> Ink {
        match self {
            Self::Snoop | Self::Rejected => Ink::Bad,
            _ => Ink::Accent,
        }
    }

    /// Trips a second.
    fn speed(self) -> f64 {
        match self {
            Self::Repair | Self::Undo => 1.0,
            Self::Answer => 1.35,
            Self::Rejected => 2.7,
            _ => 1.7,
        }
    }
}

struct Packet {
    from: Part,
    to: Part,
    trip: Trip,
    sway: f64,
    p: f64,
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
    /// `scenes.css` makes the canvas tall on phones, and this follows it.
    fn small(&self) -> bool {
        self.surface.h > self.surface.w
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
            (Part::You, true) => (0.135, 0.13),
            (Part::Snoop, true) => (0.135, 0.68),
            (Part::Door, true) => (0.5, 0.2),
            (Part::Site, true) => (0.5, 0.52),
            (Part::Recorder, true) => (0.81, 0.52),
            (Part::Gardener, true) => (0.5, 0.84),
            (Part::Undo, true) => (0.81, 0.84),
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

    fn send(&mut self, from: Part, to: Part, trip: Trip, sway: f64) {
        self.packets.push(Packet {
            from,
            to,
            trip,
            sway,
            p: 0.0,
        });
    }

    fn visit(&mut self, sway: f64) {
        self.send(Part::You, Part::Door, Trip::Knock, sway);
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
                self.send(Part::Snoop, Part::Door, Trip::Snoop, 0.0);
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
            Trip::Knock => self.send(Part::Door, Part::Site, Trip::Request, p.sway),
            Trip::Request => {
                self.send(Part::Site, Part::You, Trip::Answer, p.sway);
                if !self.unplugged {
                    self.send(Part::Site, Part::Recorder, Trip::Note, p.sway);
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
                self.send(Part::Door, Part::Snoop, Trip::Rejected, 0.0);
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
                    self.send(Part::Gardener, Part::Site, trip, 0.0);
                } else {
                    self.say("It has two minutes to look healthy again. It doesn't.");
                    self.whirl = 1.0;
                    self.send(Part::Undo, Part::Site, trip, 0.0);
                }
            }
        }
        for p in &mut self.packets {
            p.p += dt * p.trip.speed();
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
}

impl Scene for SiteMap {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn busy(&self) -> bool {
        !self.packets.is_empty()
            || self.crowd > 0
            || self.pending.is_some()
            || self.refused > 0.0
            || self.whirl > 0.0
            || self.glow.iter().any(|glow| *glow > 0.0)
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        self.step(if env.calm { tick.dt * 12.0 } else { tick.dt }, env.calm);
        let pen = env.pen(&mut self.surface);
        self.draw(&pen, if env.calm { 1.0 } else { tick.t });
    }
}
