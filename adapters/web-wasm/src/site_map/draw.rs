//! Draws the server's parts, the wires between them, and what's on its way.

use super::{SiteMap, Trip};
use crate::pen::{Align, Ink, LINE, Look, Mouth, Part as Shape, Pen, ease, lerp};
use sim_kernel::edge::Part;
use std::f64::consts::{PI, TAU};

const LINKS: [(Part, Part); 6] = [
    (Part::You, Part::Door),
    (Part::Snoop, Part::Door),
    (Part::Door, Part::Site),
    (Part::Site, Part::Recorder),
    (Part::Gardener, Part::Site),
    (Part::Undo, Part::Site),
];

impl SiteMap {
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

    pub(super) fn draw(&self, pen: &Pen, t: f64) {
        self.draw_rooms(pen);
        pen.dashes(2.0, 6.0);
        for (a, b) in LINKS {
            let cut = self.unplugged && b == Part::Recorder;
            let ink = if cut { Ink::Bad } else { Ink::Muted };
            pen.line(&[self.place(a), self.place(b)], ink, LINE);
        }
        let back: Vec<_> = (0..=20)
            .map(|i| self.route(Part::Site, Part::You, 0.0, f64::from(i) / 20.0))
            .collect();
        pen.line(&back, Ink::Muted, LINE);
        pen.no_dashes();

        for p in &self.packets {
            let (x, y) = self.route(p.from, p.to, p.sway, ease(p.p));
            pen.ring(x, y, if self.small() { 5.0 } else { 7.0 }, p.trip.ink());
        }
        for part in Part::ALL {
            self.draw_place(pen, part, t);
        }
    }

    /// The server, and the sealed room inside it.
    fn draw_rooms(&self, pen: &Pen) {
        let (w, h) = (self.surface.w, self.surface.h);
        let small = self.small();
        let (server, room) = if small {
            (
                (w * 0.27, h * 0.05, w * 0.715, h * 0.9),
                (w * 0.31, h * 0.42, w * 0.655, h * 0.2),
            )
        } else {
            (
                (w * 0.255, h * 0.04, w * 0.735, h * 0.93),
                (w * 0.505, h * 0.075, w * 0.475, h * 0.455),
            )
        };
        let outline = |(x, y, w, h): (f64, f64, f64, f64), r: f64, ink: Ink| {
            // Half a pixel in, so a one pixel edge stays sharp.
            pen.trace_box(
                x.round() + 0.5,
                y.round() + 0.5,
                w.round(),
                h.round(),
                [r; 4],
            );
            pen.stroke(ink, 1.0);
        };
        outline(server, 16.0, Ink::Line);
        pen.fill(Ink::Surface);
        pen.c.fill();
        pen.c.stroke();
        pen.dashes(6.0, 6.0);
        outline(room, 8.0, Ink::Line);
        pen.c.stroke();
        pen.no_dashes();
        if !small {
            let note = "Sealed room, no internet";
            let (x, y) = (room.0 + room.2 - 16.0, room.1 + 24.0);
            pen.note(note, x, y, 14.0, Ink::Muted, Align::Right);
        }
    }

    fn draw_place(&self, pen: &Pen, part: Part, t: f64) {
        let small = self.small();
        let size = if small {
            0.68
        } else {
            (self.surface.w / 1000.0 + 0.12).min(1.0)
        };
        let (x, y) = self.place(part);
        let glow = self.glow[part as usize];
        let grow = 1.0 + glow * 0.12 + if self.hover == Some(part) { 0.07 } else { 0.0 };
        let lean = match part {
            Part::Site if self.leaning => 0.2,
            Part::Recorder if self.unplugged => 0.16,
            _ => 0.0,
        };
        pen.at(x, y, size * grow, lean, || self.draw_part(pen, part, t));

        let fs = if small { 14.0 } else { 17.0 };
        let ly = y + if small { 38.0 } else { 54.0 } * size.max(0.8) + 6.0;
        pen.font(fs, 600);
        let lw = pen.width_of(part.label()) + 16.0;
        let (back, ink) = if glow > 0.0 {
            (Ink::Accent, Ink::OnAccent)
        } else if matches!(part, Part::You | Part::Snoop) {
            (Ink::Canvas, Ink::Text)
        } else {
            (Ink::Surface, Ink::Text)
        };
        pen.panel(x - lw / 2.0, ly - fs - 2.0, lw, fs + 10.0, 4.0, back);
        pen.text(part.label(), x, ly, fs, 600, ink, Align::Center);
    }

    fn draw_part(&self, pen: &Pen, part: Part, t: f64) {
        match part {
            Part::You => pen.art(&LAPTOP),
            Part::Snoop => pen.art(&SNOOP),
            Part::Door => {
                pen.art(&[Shape::Fill(
                    Ink::Canvas,
                    "M-32 22V-26A32 32 0 0 1 32 -26V22Z",
                )]);
                let letting_in = self.packets.iter().any(|p| p.trip == Trip::Request);
                pen.c.save();
                let _ = pen.c.translate(-22.0, 0.0);
                if letting_in && self.refused == 0.0 {
                    let _ = pen.c.scale(0.35, 1.0);
                }
                pen.art(&[Shape::Fill(Ink::Fill, "M0 22V-24A22 22 0 0 1 44 -24V22Z")]);
                pen.dot(35.0, 0.0, 3.5, Ink::Text);
                pen.c.restore();
                if self.refused > 0.0 {
                    pen.words("No.", -68.0, 26.0, Ink::Bad);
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
            Part::Undo => pen.at(0.0, -10.0, 1.0, -self.whirl * TAU * 2.0, || {
                pen.at(0.0, 10.0, 1.0, 0.0, || pen.art(&UNDO));
            }),
        }
    }
}

const LAPTOP: [Shape; 3] = [
    Shape::Fill(
        Ink::Surface,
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
    Shape::Fill(Ink::Canvas, "M-18 -22h36v14h-36Z"),
    Shape::Solid("M-11 -15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0ZM5 -15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
];
const NOTEBOOK: [Shape; 3] = [
    Shape::Fill(
        Ink::Canvas,
        "M-34 -44h58a6 6 0 0 1 6 6v54a6 6 0 0 1 -6 6h-58Z",
    ),
    Shape::Fill(Ink::Fill, "M-34 -44h13v66h-13Z"),
    Shape::Line("M-9 -24h26M-9 -10h26M-9 4h15M-40 -30h12M-40 -10h12M-40 10h12"),
];
const HELMET: [Shape; 3] = [
    Shape::Fill(
        Ink::Canvas,
        "M-24 -14h48a6 6 0 0 1 6 6v28h-60v-28a6 6 0 0 1 6 -6Z",
    ),
    Shape::Fill(Ink::Canvas, "M22 -34A22 22 0 1 1 21.9 -35Z"),
    Shape::Fill(Ink::Fill, "M-10 -42h24a5 5 0 0 1 5 5v5a5 5 0 0 1 -5 5h-24Z"),
];
const UNDO: [Shape; 2] = [
    Shape::Fill(Ink::Canvas, "M36 -10A36 32 0 1 1 35.9 -11Z"),
    Shape::Line("M-14 -14H8a11 11 0 0 1 0 22H-8M-14 -14l9 -9M-14 -14l9 9"),
];
