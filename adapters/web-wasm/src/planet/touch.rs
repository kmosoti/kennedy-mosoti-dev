//! What a visitor can do to the planet: spin it, poke or plant a server, and
//! pick up the duck.

use super::{Planet, RADIUS, Server, polar, wrap};
use crate::pen::{lerp, pick, rnd};
use crate::stage::{cursor, html, listen};
use sim_kernel::gardener::Need;
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Document, Event, HtmlElement, MouseEvent, PointerEvent, TouchEvent};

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

pub(super) struct Drag {
    pub duck: bool,
    start: (f64, f64),
    last: (f64, f64),
    moved: f64,
    time: f64,
}

pub(super) fn wire(planet: &Rc<RefCell<Planet>>, doc: &Document) {
    let el: HtmlElement = planet.borrow().surface.canvas.clone().into();

    let p = Rc::clone(planet);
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
    let p = Rc::clone(planet);
    listen(&el, "pointerdown", move |e: PointerEvent| {
        let mut p = p.borrow_mut();
        let _ = p.surface.canvas.set_pointer_capture(e.pointer_id());
        let at = p.locate(&e);
        p.press(at, e.time_stamp());
    });
    let p = Rc::clone(planet);
    listen(&el, "pointermove", move |e: PointerEvent| {
        let mut p = p.borrow_mut();
        let at = p.locate(&e);
        p.pointer_to(at, e.time_stamp());
    });
    for (kind, tap) in [("pointerup", true), ("pointercancel", false)] {
        let p = Rc::clone(planet);
        listen(&el, kind, move |e: PointerEvent| {
            p.borrow_mut().release(e.time_stamp(), tap);
        });
    }
    let p = Rc::clone(planet);
    listen(&el, "pointerleave", move |_: Event| {
        let mut p = p.borrow_mut();
        if p.drag.is_none() {
            p.pointer = None;
        }
    });
    if let Some(btn) = html(doc, "btn-trouble") {
        let p = Rc::clone(planet);
        listen(&btn, "click", move |_: MouseEvent| {
            let mut p = p.borrow_mut();
            p.cause_trouble();
            p.say("Oh no. Look what you've done. Help is coming.");
        });
    }
}

impl Planet {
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
}
