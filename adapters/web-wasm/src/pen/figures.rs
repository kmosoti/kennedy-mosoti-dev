//! The characters that turn up in more than one scene.

use super::{Ink, LINE, Part, Pen};
use std::f64::consts::{PI, TAU};

const DUCK_BODY: &str = "M-36 14C-36 2 -30 -2 -20 0C-10 2 -4 0 -4 -6A21 21 0 1 1 30 -4C36 4 34 34 6 36C-20 38 -36 32 -36 14Z";
const DUCK_HELMET: [Part; 1] = [Part::Fill(Ink::Glass, "M0 -56a56 56 0 1 1 -.1 0Z")];
const DUCK_FACE: [Part; 3] = [
    Part::Fill(
        Ink::Fill,
        "M32 -22C42 -24 46 -18 44 -14C40 -10 34 -10 31 -11Z",
    ),
    Part::Solid("M15.8 -22a3.2 3.2 0 1 0 6.4 0a3.2 3.2 0 1 0 -6.4 0Z"),
    Part::Line("M-18 14c8 10 22 8 26 -4"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mouth {
    Happy,
    Sad,
    Oh,
    Flat,
}

/// How a server looks at this moment.
#[derive(Clone, Copy)]
pub struct Look {
    pub mouth: Mouth,
    pub gaze: (f64, f64),
    pub lamp: Ink,
    pub t: f64,
    pub seed: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            mouth: Mouth::Happy,
            gaze: (0.0, 0.0),
            lamp: Ink::Good,
            t: 1.0,
            seed: 0.0,
        }
    }
}

impl Pen<'_> {
    /// The rubber duck, in the color of whatever is happening to it.
    pub fn duck(&self, body: Ink) {
        self.art(&DUCK_HELMET);
        self.paths.with(DUCK_BODY, |p| {
            self.fill(body);
            self.c.fill_with_path_2d(p);
        });
        self.path(DUCK_BODY, body.text(), LINE);
        self.art(&DUCK_FACE);
    }

    pub fn mouth(&self, mouth: Mouth, scale: f64, ink: Ink) {
        let (g, s) = (&self.c, scale);
        g.begin_path();
        match mouth {
            Mouth::Happy => {
                g.move_to(-5.0 * s, 0.0);
                g.quadratic_curve_to(0.0, 6.0 * s, 5.0 * s, 0.0);
            }
            Mouth::Sad => {
                g.move_to(-5.0 * s, 4.0 * s);
                g.quadratic_curve_to(0.0, -2.0 * s, 5.0 * s, 4.0 * s);
            }
            Mouth::Oh => {
                let _ = g.arc(0.0, 3.0 * s, 3.0 * s, 0.0, TAU);
            }
            Mouth::Flat => {
                g.move_to(-5.0 * s, 2.0 * s);
                g.line_to(5.0 * s, 2.0 * s);
            }
        }
        self.stroke(ink, LINE);
        g.stroke();
    }

    /// Two eyes, centered on the origin. They blink now and then, but never in
    /// the last frame, which stays on screen.
    pub fn eyes(&self, apart: f64, size: f64, t: f64, ink: Ink) {
        let blink = !self.last && t % 4.3 > 4.18;
        let open = if blink { size * 0.2 } else { size };
        self.fill(ink);
        for x in [-apart, apart] {
            self.c.begin_path();
            let _ = self.c.ellipse(x, 0.0, size, open, 0.0, 0.0, TAU);
            self.c.fill();
        }
    }

    pub fn closed_eyes(&self, apart: f64, size: f64, ink: Ink) {
        self.stroke(ink, LINE);
        for x in [-apart, apart] {
            self.c.begin_path();
            let _ = self.c.arc(x, -2.0, size, 0.0, PI);
            self.c.stroke();
        }
    }

    /// A server standing on the origin.
    pub fn server(&self, w: f64, h: f64, look: Look) {
        self.boxed(-w / 2.0, -h, w, h, 4.0, Ink::Surface);
        let mut y = -h + 37.0;
        while y < -7.0 {
            self.line(&[(-w / 2.0 + 8.0, y), (w / 2.0 - 18.0, y)], Ink::Text, LINE);
            self.dot(w / 2.0 - 9.0, y, 2.5, look.lamp);
            y += 11.0;
        }
        let (gx, gy) = look.gaze;
        self.at(gx, -h + 13.0 + gy, 1.0, 0.0, || {
            self.eyes(7.0, 2.2, look.t + look.seed, Ink::Text);
        });
        self.at(gx * 0.5, -h + 19.0 + gy * 0.4, 1.0, 0.0, || {
            self.mouth(look.mouth, 1.0, Ink::Text);
        });
    }

    /// A robot standing on the origin. `arm` runs from 0 (down) to 1 (up).
    pub fn robot(&self, mouth: Mouth, t: f64, arm: f64) {
        self.line(&[(0.0, -92.0), (0.0, -106.0)], Ink::Text, LINE);
        self.ring(0.0, -110.0, 5.0, Ink::Fill);
        self.boxed(-24.0, -92.0, 48.0, 40.0, 12.0, Ink::Fill);
        self.at(0.0, -76.0, 1.0, 0.0, || self.eyes(9.0, 3.0, t, Ink::Text));
        self.at(0.0, -66.0, 1.0, 0.0, || self.mouth(mouth, 1.0, Ink::Text));
        self.boxed(-18.0, -50.0, 36.0, 34.0, 8.0, Ink::Surface);
        self.line(
            &[(18.0, -42.0), (32.0, -36.0 - arm * 26.0)],
            Ink::Text,
            LINE,
        );
        self.line(&[(-18.0, -42.0), (-30.0, -30.0)], Ink::Text, LINE);
        self.ring(-10.0, -7.0, 7.0, Ink::Surface);
        self.ring(10.0, -7.0, 7.0, Ink::Surface);
    }

    pub fn letter(&self, x: f64, y: f64, w: f64, h: f64, ink: Ink) {
        let edge = ink.text();
        self.boxed_in(x - w / 2.0, y - h / 2.0, w, h, [1.0; 4], ink, edge);
        let top = y - h / 2.0;
        let flap = [(x - w / 2.0, top), (x, y + 1.0), (x + w / 2.0, top)];
        self.line(&flap, edge, LINE);
    }
}
