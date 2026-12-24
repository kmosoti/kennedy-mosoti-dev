use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Align, Ink, Pen, ease, lerp, mix};
use std::f64::consts::PI;

const CLAIMS: [&str; 5] = [
    "Restarting did not fix it",
    "The duck has never been wrong",
    "Naps improve uptime",
    "The tube was full",
    "Nobody read the manual",
];
const EVIDENCE: [&str; 3] = ["Test results", "Server logs", "Photo of a duck"];
const ACTS: [&str; 3] = ["use-tests", "use-logs", "use-duck"];

static PLAN: Plan = Plan {
    nodes: &[
        node('e', "Evidence", "locked", 0.12, 0.5),
        node('c', "Checker", "needs a source", 0.5, 0.5),
        node('a', "Document A", "published", 0.88, 0.27),
        node('b', "Document B", "published", 0.88, 0.75),
    ],
    wires: &[('e', 'c'), ('c', 'a'), ('c', 'b')],
    back: None,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trip {
    Accepted,
    Bounced,
}

#[derive(Default)]
pub struct Realms {
    claim: usize,
    source: Option<usize>,
    trip: Option<Trip>,
    p: f64,
    published: Vec<&'static str>,
}

fn stone(i: usize, v: View) -> (f64, f64) {
    let i = i as f64;
    v.of((110.0, 90.0 + i * 110.0), (72.0 + i * 128.0, 66.0))
}

impl Realms {
    fn tie(&mut self, i: usize, out: &mut Out) {
        if self.trip.is_none() {
            self.source = Some(i);
            let note = if i == 2 {
                "Thin, but the rules only ask for a source."
            } else {
                "Now it has something to stand on."
            };
            out.say(format!("Tied to \"{}\". {note}", EVIDENCE[i]));
        }
    }
}

impl Demo for Realms {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        "Try to publish the claim. Then try it with some evidence."
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("publish", "Publish the claim"),
            (ACTS[0], "Use the test results"),
            (ACTS[1], "Use the server logs"),
            (ACTS[2], "Use the photo of a duck"),
        ]
    }

    fn act(&mut self, act: &str, out: &mut Out) {
        if let Some(i) = ACTS.iter().position(|a| *a == act) {
            self.tie(i, out);
        } else if self.trip.is_none() {
            self.p = 0.0;
            if self.source.is_some() {
                self.trip = Some(Trip::Accepted);
                let route = if self.published.len().is_multiple_of(2) {
                    "eca"
                } else {
                    "ecb"
                };
                out.send(route, Ink::Good);
            } else {
                self.trip = Some(Trip::Bounced);
                out.send("ec", Ink::Bad);
                out.say("Bounced. It sounds true, but nothing backs it up.");
            }
        }
    }

    fn hit(&self, p: (f64, f64), v: View) -> Option<usize> {
        (0..EVIDENCE.len()).find(|i| {
            let s = stone(*i, v);
            (p.0 - s.0).abs() < v.of(75.0, 58.0) && (p.1 - s.1).abs() < 36.0
        })
    }

    fn click(&mut self, i: usize, out: &mut Out) {
        self.tie(i, out);
    }

    fn step(&mut self, dt: f64, v: View, out: &mut Out) {
        let Some(trip) = self.trip else {
            return;
        };
        self.p += dt * if v.calm { 20.0 } else { 1.5 };
        if self.p >= 1.0 {
            if trip == Trip::Accepted {
                self.published.push(CLAIMS[self.claim % CLAIMS.len()]);
                self.claim += 1;
                self.source = None;
                out.say("Published, with its evidence attached. Here's another claim.");
            }
            self.trip = None;
            self.p = 0.0;
        }
    }

    fn draw(&self, pen: &Pen, v: View, t: f64) {
        let home = v.of((410.0, 200.0), (200.0, 190.0));
        let end = v.of((860.0, 200.0), (200.0, 400.0));
        let e = ease(self.p);
        let (along, open) = match self.trip {
            Some(Trip::Accepted) => (e, (e * PI).sin()),
            Some(Trip::Bounced) => ((e * PI).sin() * 0.42, 0.0),
            None => (0.0, 0.0),
        };
        let claim = mix(home, end, along);

        for (i, name) in EVIDENCE.iter().enumerate() {
            let s = stone(i, v);
            let tied = self.source == Some(i);
            if tied {
                let sway = (t * 2.0).sin() * 16.0 + 20.0;
                let via = ((s.0 + claim.0) / 2.0, (s.1 + claim.1) / 2.0 + sway);
                pen.curve(s, via, claim, Ink::Coral, 5.0);
            }
            let w = v.of(150.0, 116.0);
            pen.at(s.0, s.1, 1.0, (i as f64 - 1.0) * 0.03, || {
                let back = if tied { Ink::Duck } else { Ink::Bg };
                let corners = [22.0, 14.0, 18.0, 10.0];
                pen.boxed_in(-w / 2.0, -32.0, w, 64.0, corners, back, Ink::Text);
                let ink = if tied { Ink::Night } else { Ink::Text };
                pen.wrapped(name, 0.0, w - 14.0, v.of(17.0, 15.0), 600, ink);
            });
        }

        if v.small {
            let long = 120.0 - open * 60.0;
            pen.boxed(20.0, 280.0, long, 20.0, 4.0, Ink::Text);
            pen.boxed(380.0 - long, 280.0, long, 20.0, 4.0, Ink::Text);
        } else {
            let long = 110.0 - open * 70.0;
            pen.boxed(636.0, 40.0, 28.0, long, 4.0, Ink::Text);
            pen.boxed(636.0, 360.0 - long, 28.0, long, 4.0, Ink::Text);
        }

        let (dw, dh, dy) = v.of((190.0, 270.0, 65.0), (300.0, 96.0, 336.0));
        pen.boxed(end.0 - dw / 2.0, dy, dw, dh, 6.0, Ink::Bg);
        let title = "The document";
        pen.text(title, end.0, dy + 26.0, 16.0, 700, Ink::Text, Align::Center);
        let keep = v.of(5, 2);
        let first = self.published.len().saturating_sub(keep);
        for (i, claim) in self.published[first..].iter().enumerate() {
            let x = end.0 - dw / 2.0 + 18.0;
            let y = dy + v.of(56.0, 50.0) + i as f64 * v.of(42.0, 25.0);
            pen.dot(x, y - 5.0, 4.0, Ink::Coral);
            let words: Vec<_> = claim.split(' ').collect();
            let split = v.of(words.len().div_ceil(2), words.len());
            for (row, part) in [&words[..split], &words[split..]].into_iter().enumerate() {
                let (x, y) = (x + 12.0, y + row as f64 * 18.0);
                let line = part.join(" ");
                pen.text(&line, x, y, 15.0, 400, Ink::Text, Align::Left);
            }
        }

        let refused = self.trip == Some(Trip::Bounced) && self.p > 0.4;
        let shake = if refused && !v.calm {
            (self.p * 50.0).sin() * 5.0
        } else {
            0.0
        };
        let size = if self.trip == Some(Trip::Accepted) {
            lerp(1.0, 0.5, e)
        } else {
            1.0
        };
        pen.at(claim.0 + shake, claim.1, size, 0.0, || {
            let w = v.of(210.0, 250.0);
            let back = if refused { Ink::Coral } else { Ink::Duck };
            pen.boxed_in(-w / 2.0, -38.0, w, 76.0, [8.0; 4], back, Ink::Night);
            let text = CLAIMS[self.claim % CLAIMS.len()];
            pen.wrapped(text, 0.0, w - 20.0, 18.0, 700, Ink::Night);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_claim_needs_a_source_to_be_published() {
        let v = View {
            small: false,
            w: 1000.0,
            calm: false,
        };
        let (mut d, mut out) = (Realms::default(), Out::default());
        d.act("publish", &mut out);
        d.step(1.0, v, &mut out);
        assert!(d.published.is_empty());
        d.act("use-logs", &mut out);
        d.act("publish", &mut out);
        d.step(1.0, v, &mut out);
        assert_eq!(d.published, [CLAIMS[0]]);
        assert_eq!(d.source, None);
    }
}
