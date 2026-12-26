//! Draws the planet and everyone on it.

use super::{Planet, RADIUS, Server, TOP};
use crate::pen::{Align, Ink, LINE, Look, Mouth, Part, Pen, dist};
use sim_kernel::gardener::{Mood, Need};
use std::f64::consts::TAU;

impl Planet {
    pub(super) fn draw(&self, pen: &Pen, t: f64, half: f64) {
        let core = TOP + RADIUS;
        for &(a, r, depth) in &self.stars {
            let turn = (super::wrap(a + self.spin * (0.25 + depth * 0.12)) * 1.1).to_radians();
            let x = turn.sin() * (RADIUS + r);
            let y = core - turn.cos() * (RADIUS + r);
            if x.abs() < half + 20.0 {
                pen.line(&[(x - 4.0, y), (x + 4.0, y)], Ink::Line, LINE);
                pen.line(&[(x, y - 4.0), (x, y + 4.0)], Ink::Line, LINE);
            }
        }
        let across = half * 2.0 + 240.0;
        let moon = (self.spin * 4.0 + half * 0.62).rem_euclid(across) - half - 120.0;
        pen.at(moon, 64.0, 0.8, 0.0, || pen.art(&MOON));

        pen.ring(0.0, core, RADIUS, Ink::Canvas);
        for i in 0..40 {
            let a = self.seen_at(f64::from(i) * 9.0);
            if a.abs() < self.view + 3.0 {
                pen.at(0.0, core, 1.0, a.to_radians(), || {
                    let y = -RADIUS;
                    if i % 3 == 0 {
                        let pebble = [(-20.0, y + 62.0), (-6.0, y + 70.0), (12.0, y + 62.0)];
                        pen.line(&pebble, Ink::Line, LINE);
                    } else {
                        pen.line(&[(-14.0, y + 34.0), (10.0, y + 34.0)], Ink::Line, LINE);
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
        let held = self.drag.as_ref().is_some_and(|d| d.duck);
        pen.at(self.duck.at.0, self.duck.at.1, 0.92, self.duck.turn, || {
            pen.duck(if held { Ink::Accent } else { Ink::Duck });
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
        let well = s.need.is_none();
        let look = Look {
            mouth: if well { Mouth::Happy } else { Mouth::Sad },
            gaze,
            lamp: if well { Ink::Good } else { Ink::Bad },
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
                    pen.ring(0.0, -s.h - 30.0, 20.0, Ink::Accent);
                    pen.at(0.0, -s.h - 30.0, 0.8, 0.0, || {
                        let sign = match need {
                            Need::Thirsty => DROP,
                            Need::Hot => FLAME,
                            Need::Unplugged => PLUG,
                            Need::Lonely => HEART,
                        };
                        pen.symbol(sign, Ink::OnAccent);
                    });
                }
                if s.joy > 0.0 {
                    pen.alpha(s.joy);
                    for n in 0..6 {
                        let (sin, cos) = (f64::from(n) / 6.0 * TAU).sin_cos();
                        let r = (1.0 - s.joy) * 46.0;
                        let (x, y) = (cos * r, -s.h / 2.0 + sin * r * 1.1);
                        pen.dot(x, y, 4.0, Ink::AccentLine);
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
                pen.boxed(-5.5, 0.0, 11.0, 25.0, 2.0, Ink::Surface);
            });
        }
        pen.boxed(-25.0, -68.0, 50.0, 44.0, 7.0, Ink::Surface);
        pen.ring(0.0, -86.0, 24.0, Ink::Surface);
        pen.boxed(-10.0, -95.0, 28.0, 18.0, 6.0, Ink::Fill);
        if mood == Mood::Nap {
            pen.line(&[(-1.0, -86.0), (9.0, -86.0)], Ink::Text, LINE);
        } else {
            pen.line(&[(8.0, -90.0), (12.0, -90.0)], Ink::Text, LINE);
        }

        let arm = match (mood, need) {
            (_, Some(_)) => -0.18 + if moving { (t * 9.0).sin() * 0.1 } else { 0.0 },
            (Mood::Celebrate, _) => -1.1,
            (Mood::Notice, _) => -0.5,
            _ => 0.15,
        };
        pen.at(14.0, -54.0, 1.0, arm, || {
            pen.boxed(0.0, -5.0, 28.0, 11.0, 5.0, Ink::Surface);
            match need {
                Some(Need::Hot) => pen.art(&FAN),
                Some(Need::Unplugged) => pen.art(&HELD_PLUG),
                Some(Need::Lonely) => {}
                Some(Need::Thirsty) | None => pen.art(&WATERING_CAN),
            }
        });
        self.draw_remedy(pen, need, t);
        if mood == Mood::Dizzy {
            for i in 0..3 {
                let (sin, cos) = (t * 6.0 + f64::from(i) * 2.1).sin_cos();
                pen.dot(cos * 24.0, -116.0 + sin * 6.0, 3.0, Ink::Text);
            }
        }
        // Letters would read backwards while it faces left.
        let upright = |x: f64, y: f64, s: &str, size: f64| {
            pen.at(x, y, 1.0, 0.0, || {
                if self.facing < 0.0 {
                    pen.flip();
                }
                pen.text(s, 0.0, 0.0, size, 700, Ink::Text, Align::Center);
            });
        };
        match mood {
            Mood::Notice => upright(0.0, -122.0, "!", 34.0),
            Mood::Nap => {
                for i in 0..3 {
                    let p = self.cycle(t, 0.35, f64::from(i) / 3.0);
                    pen.alpha(1.0 - p);
                    upright(24.0 + p * 18.0, -104.0 - p * 34.0, "z", 20.0);
                }
                pen.alpha(1.0);
            }
            _ => {}
        }
        c.restore();
    }

    /// How far along a repeating movement is, from 0 to 1.
    fn cycle(&self, t: f64, rate: f64, shift: f64) -> f64 {
        if self.calm {
            shift
        } else {
            (t * rate + shift).fract()
        }
    }

    /// Water, a breeze, or a hug, on its way to the server.
    fn draw_remedy(&self, pen: &Pen, need: Option<Need>, t: f64) {
        match need {
            Some(Need::Thirsty) => {
                for i in 0..5 {
                    let p = self.cycle(t, 1.8, f64::from(i) / 5.0);
                    let x = 78.0 + p * 12.0 + f64::from(i % 2) * 5.0;
                    let y = -60.0 + p * 40.0;
                    pen.alpha(1.0 - p * 0.6);
                    pen.line(&[(x, y), (x + 2.0, y + 8.0)], Ink::Text, LINE);
                }
            }
            Some(Need::Hot) => {
                for i in 0..3 {
                    let p = self.cycle(t, 1.5, f64::from(i) / 3.0);
                    let (x, y) = (84.0 + p * 18.0, -66.0 + f64::from(i) * 12.0);
                    pen.alpha(1.0 - p);
                    pen.line(&[(x, y), (x + 12.0, y)], Ink::Text, LINE);
                }
            }
            Some(Need::Lonely) => {
                let p = self.cycle(t, 0.8, 0.2);
                pen.alpha(1.0 - p);
                pen.at(48.0, -96.0 - p * 30.0, 0.8, 0.0, || {
                    pen.symbol(HEART, Ink::AccentLine);
                });
            }
            _ => {}
        }
        pen.alpha(1.0);
    }
}

const MOON: [Part; 2] = [
    Part::Fill(Ink::Fill, "M40 0A40 40 0 1 1 39.9 -1Z"),
    Part::Line(
        "M-39 -10C-88 8 -84 30 -20 20C44 10 92 -18 78 -30C70 -36 54 -32 37 -20M-14 -20h10M8 8h12",
    ),
];
const LOOSE_CABLE: [Part; 2] = [
    Part::Line("M0 -10q-16 2 -18 12"),
    Part::Fill(Ink::Surface, "M-26 -2h14v10h-14Z"),
];
const DROP: &str = "M0 -13C9 -2 10 3 7 8A9 9 0 0 1 -7 8C-10 3 -9 -2 0 -13Z";
const FLAME: &str = "M0 -14C10 -4 12 4 7 10A10 10 0 0 1 -7 10C-12 3 -5 0 -5 -6C-1 -5 0 -9 0 -14Z";
const PLUG: &str = "M-7 -9h14v12h-14ZM-4 -9v-5M4 -9v-5M0 3v9";
const HEART: &str = "M0 11C-20 -3 -11 -15 0 -6C11 -15 20 -3 0 11Z";
const FAN: [Part; 1] = [Part::Fill(Ink::Fill, "M30 0L60 -26A34 34 0 0 1 60 26Z")];
const HELD_PLUG: [Part; 1] = [Part::Fill(Ink::Fill, "M30 -8h18v16h-18ZM48 -4h9M48 4h9")];
const WATERING_CAN: [Part; 1] = [Part::Fill(
    Ink::Fill,
    "M26 2h22v22h-22ZM48 14l16 -13M30 2a8 8 0 0 1 14 0",
)];
