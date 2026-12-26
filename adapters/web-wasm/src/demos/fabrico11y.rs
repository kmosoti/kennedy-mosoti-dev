use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Align, Ink, Look, Mouth, Part, Pen, ease, mix};
use std::f64::consts::PI;

/// Letters the local store shows before the servers have to hold theirs back.
const SHELF: usize = 40;

static PLAN: Plan = Plan {
    nodes: &[
        node('s', "Servers", "logs and timings", 0.0, 0.0),
        node('l', "Local store", "holds on", 0.5, 0.0),
        node('m', "Main store", "keep and search", 1.0, 0.0),
    ],
    wires: &[('s', 'l'), ('l', 'm')],
    back: None,
};

struct Letter {
    /// Which server sent it, or `None` once it has left the local store.
    from: Option<usize>,
    p: f64,
}

pub struct FabricO11y {
    cut: bool,
    waiting: usize,
    sent: usize,
    flying: Vec<Letter>,
    next_in: f64,
    next_out: f64,
    gulp: f64,
}

/// Already under way, so there's something to see before anyone touches it.
impl Default for FabricO11y {
    fn default() -> Self {
        let mut fresh = Self {
            cut: false,
            waiting: 0,
            sent: 0,
            flying: Vec::new(),
            next_in: 0.0,
            next_out: 0.0,
            gulp: 0.0,
        };
        for _ in 0..40 {
            fresh.flow(0.05);
        }
        fresh
    }
}

struct Layout {
    servers: [(f64, f64); 4],
    local: (f64, f64),
    main: (f64, f64),
    /// The local store's size.
    shelf: (f64, f64),
    /// Where the cable leaves one store and enters the other.
    cable: ((f64, f64), (f64, f64)),
}

fn layout(v: View) -> Layout {
    v.of(
        Layout {
            servers: [(90.0, 96.0), (90.0, 180.0), (90.0, 264.0), (90.0, 348.0)],
            local: (470.0, 300.0),
            main: (870.0, 300.0),
            shelf: (150.0, 200.0),
            cable: ((546.0, 210.0), (808.0, 210.0)),
        },
        Layout {
            servers: [(62.0, 88.0), (154.0, 88.0), (246.0, 88.0), (338.0, 88.0)],
            local: (200.0, 262.0),
            main: (200.0, 426.0),
            shelf: (220.0, 116.0),
            cable: ((200.0, 265.0), (200.0, 342.0)),
        },
    )
}

impl FabricO11y {
    /// Moves the letters along, and says whether the servers had to hold back.
    fn flow(&mut self, dt: f64) -> bool {
        let mut held = false;
        self.next_in += dt;
        if self.next_in > 0.34 {
            self.next_in = 0.0;
            let coming = self.flying.iter().filter(|l| l.from.is_some()).count();
            if self.waiting + coming < SHELF {
                self.sent += 1;
                self.flying.push(Letter {
                    from: Some([0, 2, 1, 3][self.sent % 4]),
                    p: 0.0,
                });
            } else {
                held = self.cut;
            }
        }
        self.next_out += dt;
        if !self.cut && self.waiting > 0 && self.next_out > 0.12 {
            self.next_out = 0.0;
            self.waiting -= 1;
            self.flying.push(Letter { from: None, p: 0.0 });
        }
        self.gulp = (self.gulp - dt * 4.0).max(0.0);
        let (waiting, gulp) = (&mut self.waiting, &mut self.gulp);
        self.flying.retain_mut(|l| {
            l.p += dt * if l.from.is_some() { 1.2 } else { 2.0 };
            if l.p >= 1.0 {
                if l.from.is_some() {
                    *waiting += 1;
                } else {
                    *gulp = 1.0;
                }
            }
            l.p < 1.0
        });
        held
    }

    fn toggle(&mut self, out: &mut Out) {
        self.cut = !self.cut;
        out.cut = Some(self.cut.then_some(('l', 'm')));
        out.say(if self.cut {
            "Snip. The servers haven't noticed, and the letters are piling up safely."
        } else {
            "Reconnected. Everything that was waiting goes through."
        });
    }
}

impl Demo for FabricO11y {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        "Letters are flowing. Now cut the cable."
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        let label = if self.cut {
            "Fix the cable"
        } else {
            "Cut the cable"
        };
        vec![("cable", label)]
    }

    fn act(&mut self, _act: &str, out: &mut Out) {
        self.toggle(out);
    }

    fn hit(&self, p: (f64, f64), v: View) -> Option<usize> {
        let (a, b) = layout(v).cable;
        let near = if v.small {
            p.1 > a.1 && p.1 < b.1 && (p.0 - a.0).abs() < 90.0
        } else {
            p.0 > a.0 && p.0 < b.0 && (p.1 - a.1).abs() < 60.0
        };
        near.then_some(0)
    }

    fn click(&mut self, _i: usize, out: &mut Out) {
        self.toggle(out);
    }

    /// The letters never stop, so this only moves while someone is watching.
    fn busy(&self) -> bool {
        false
    }

    fn step(&mut self, dt: f64, _v: View, out: &mut Out) {
        if self.flow(dt) {
            out.say("Forty waiting, and the shelf is full. The servers hold theirs back. Probably time to fix that cable.");
        }
    }

    fn draw(&self, pen: &Pen, v: View, t: f64) {
        let at = layout(v);
        let (a, b) = at.cable;
        let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        if self.cut {
            let s = if v.calm { 0.0 } else { (t * 3.0).sin() * 5.0 };
            let (e1, e2) = if v.small {
                (
                    ((166.0 + s, mid.1 - 8.0), (190.0, mid.1 - 14.0)),
                    ((234.0 - s, mid.1 + 8.0), (210.0, mid.1 + 14.0)),
                )
            } else {
                (
                    ((mid.0 - 46.0, 264.0 + s), (mid.0 - 50.0, 210.0)),
                    ((mid.0 + 46.0, 264.0 - s), (mid.0 + 50.0, 210.0)),
                )
            };
            pen.curve(a, e1.1, e1.0, Ink::Bad, 6.0);
            pen.curve(b, e2.1, e2.0, Ink::Bad, 6.0);
        } else {
            let sag = v.of(22.0, 0.0);
            pen.curve(a, (mid.0, mid.1 + sag), b, Ink::Text, 6.0);
            let hint = "Click to cut";
            if v.small {
                let (x, y) = (mid.0 - 20.0, mid.1 + 5.0);
                pen.note(hint, x, y, 17.0, Ink::Muted, Align::Right);
            } else {
                pen.note(hint, mid.0, 262.0, 15.0, Ink::Muted, Align::Center);
            }
        }
        for (i, s) in at.servers.iter().enumerate() {
            pen.at(s.0, s.1, v.of(1.05, 0.95), 0.0, || {
                let look = Look {
                    t,
                    seed: i as f64,
                    ..Look::default()
                };
                pen.server(50.0, 54.0, look);
            });
        }

        let (sw, sh) = at.shelf;
        let (lx, ly) = at.local;
        pen.boxed(lx - sw / 2.0, ly - sh, sw, sh, 8.0, Ink::Surface);
        let (cols, w, h, step) = v.of((4, 30.0, 15.0, 18.0), (8, 21.0, 14.0, 18.0));
        for i in 0..self.waiting {
            let x = lx + ((i % cols) as f64 - (cols - 1) as f64 / 2.0) * (w + 4.0);
            let y = ly - 13.0 - (i / cols) as f64 * step;
            pen.letter(x, y, w, h, Ink::Fill);
        }
        let count = format!("{} waiting", self.waiting);
        if v.small {
            let y = ly - sh - 9.0;
            let (l, r) = (lx - sw / 2.0, lx + sw / 2.0);
            pen.text("Local store", l, y, 17.0, 600, Ink::Text, Align::Left);
            if self.cut {
                pen.note(&count, r, y, 17.0, Ink::Text, Align::Right);
            }
        } else {
            pen.label("Local store", lx, ly + 28.0, 17.0);
            if self.cut {
                pen.note(&count, lx, ly - sh - 14.0, 17.0, Ink::Text, Align::Center);
            }
        }

        let (mx, my) = at.main;
        pen.at(
            mx,
            my,
            v.of(1.2, 0.68) * (1.0 + self.gulp * 0.03),
            0.0,
            || {
                pen.art(&BARREL);
                pen.at(0.0, -66.0, 1.0, 0.0, || {
                    pen.eyes(12.0, 3.0, t, Ink::Text);
                    pen.at(0.0, 10.0, 1.0, 0.0, || {
                        let mouth = if self.cut { Mouth::Flat } else { Mouth::Happy };
                        pen.mouth(mouth, 1.0, Ink::Text);
                    });
                });
            },
        );
        if v.small {
            let (x, y) = (mx + 46.0, my - 30.0);
            pen.text("Main store", x, y, 17.0, 600, Ink::Text, Align::Left);
        } else {
            pen.label("Main store", mx, my + 28.0, 17.0);
        }

        for l in &self.flying {
            let (from, to, lift) = match l.from {
                Some(i) => (
                    (at.servers[i].0, at.servers[i].1 - 30.0),
                    (lx, ly - sh / 2.0),
                    v.of(40.0, 0.0),
                ),
                None => (a, b, 0.0),
            };
            let e = ease(l.p);
            let (x, y) = mix(from, to, e);
            pen.letter(x, y - (e * PI).sin() * lift, 24.0, 17.0, Ink::Accent);
        }
    }
}

const BARREL: [Part; 2] = [
    Part::Fill(Ink::Fill, "M-50 -120V-14A50 14 0 0 0 50 -14V-120"),
    Part::Fill(
        Ink::Surface,
        "M-50 -120A50 14 0 1 0 50 -120A50 14 0 1 0 -50 -120Z",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    const V: View = View {
        small: false,
        w: 1000.0,
        calm: false,
    };

    #[test]
    fn a_link_that_is_up_leaves_no_backlog() {
        let mut d = FabricO11y {
            waiting: SHELF,
            ..FabricO11y::default()
        };
        for _ in 0..400 {
            d.step(0.05, V, &mut Out::default());
        }
        assert!(d.waiting < 3);
    }
}
