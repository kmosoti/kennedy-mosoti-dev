use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Ink, LINE, Mouth, Pen, approach, ease, lerp, mix};
use sim_kernel::hexcore::{ACTIONS, OPENING};

/// When the verdict is in, in seconds after a fix goes in.
const VERDICT: f64 = 2.6;
/// How long a proven fix then takes to reach the project.
const ARRIVE: f64 = 0.7;

/// A fix the robot is proud of, and what the test really says about it.
struct Fix {
    act: &'static str,
    passes_before: bool,
    passes_after: bool,
    verdict: &'static str,
}

const FIXES: [Fix; 3] = [
    Fix {
        act: "fix-one",
        passes_before: false,
        passes_after: false,
        verdict: "Still broken after the fix. The robot was very confident, though.",
    },
    Fix {
        act: "fix-two",
        passes_before: true,
        passes_after: true,
        verdict: "It passed before the fix too, so the test proves nothing. Door stays shut.",
    },
    Fix {
        act: "fix-three",
        passes_before: false,
        passes_after: true,
        verdict: "Failed before, passes after. That's proof, so the door opens.",
    },
];

impl Fix {
    /// Only a test that goes from failing to passing proves anything.
    fn proven(&self) -> bool {
        !self.passes_before && self.passes_after
    }
}

static PLAN: Plan = Plan {
    nodes: &[
        node('a', "Assistant", "suggests a fix", 0.0, 0.0),
        node('h', "HexCore", "checks the rules", 1.0 / 3.0, 0.0),
        node('f', "Facts", "about this code", 2.0 / 3.0, 0.0),
        node('p', "Proof", "or no deal", 1.0, 0.0),
    ],
    wires: &[('a', 'h'), ('h', 'f'), ('f', 'p')],
    back: None,
};

#[derive(Default)]
pub struct HexCore {
    fix: Option<usize>,
    time: f64,
    door: f64,
    expired: bool,
}

impl HexCore {
    fn has_proof(&self) -> bool {
        self.time >= VERDICT && !self.expired && self.fix.is_some_and(|i| FIXES[i].proven())
    }

    fn door_goal(&self) -> f64 {
        if self.has_proof() { 1.0 } else { 0.0 }
    }
}

impl Demo for HexCore {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        OPENING
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        ACTIONS.to_vec()
    }

    fn act(&mut self, act: &str, out: &mut Out) {
        if let Some(i) = FIXES.iter().position(|f| f.act == act) {
            self.fix = Some(i);
            self.time = 0.0;
            self.expired = false;
            out.say("\"Fixed it!\" says the robot. \"No need to check.\"");
            out.send("ahf", Ink::Accent);
        } else if self.has_proof() {
            self.expired = true;
            out.say(
                "The code moved on, so the old proof is torn up. The robot has to earn it again.",
            );
            out.send("pf", Ink::Bad);
        } else {
            out.say("There's no proof to tear up yet. Find the fix that really works first.");
        }
    }

    fn busy(&self) -> bool {
        let settling = (self.door - self.door_goal()).abs() > 0.005;
        settling || self.fix.is_some() && self.time < VERDICT + ARRIVE
    }

    fn step(&mut self, dt: f64, v: View, out: &mut Out) {
        let before = self.time;
        self.time += if v.calm { dt * 9.0 } else { dt };
        if let Some(i) = self.fix
            && before < VERDICT
            && self.time >= VERDICT
        {
            out.say(FIXES[i].verdict);
            if FIXES[i].proven() {
                out.send("fp", Ink::Good);
            }
        }
        self.door = lerp(self.door, self.door_goal(), approach(6.0, dt));
    }

    fn draw(&self, pen: &Pen, v: View, t: f64) {
        let (bw, bh) = v.of((150.0, 150.0), (140.0, 120.0));
        let top = v.of(60.0, 34.0);
        let (before, after) = v.of((390.0, 580.0), (110.0, 290.0));
        let (rx, ry) = v.of((130.0, 290.0), (90.0, 396.0));
        let fix = self.fix.map(|i| &FIXES[i]);
        let judged = self.time >= VERDICT;
        let proof = self.has_proof();

        let (l, r) = v.of((40.0, 230.0), (20.0, 170.0));
        pen.line(&[(l, ry + 1.0), (r, ry + 1.0)], Ink::Text, LINE);
        pen.at(rx, ry, v.of(1.35, 1.25), 0.0, || {
            let sheepish = fix.is_some() && judged && !proof;
            let mouth = if sheepish { Mouth::Oh } else { Mouth::Happy };
            let arm = if fix.is_some() && self.time < 0.8 {
                1.0
            } else {
                0.0
            };
            pen.robot(mouth, t, arm);
        });

        let results = [
            (before, "Before the fix", 1.2, fix.map(|f| f.passes_before)),
            (after, "After the fix", 2.1, fix.map(|f| f.passes_after)),
        ];
        for (x, label, when, passed) in results {
            pen.boxed(x - bw / 2.0, top, bw, bh, 8.0, Ink::Surface);
            pen.label(label, x, top + bh + 24.0, 17.0);
            let shown = passed.filter(|_| self.time > when);
            let ink = match shown {
                Some(true) => Ink::Good,
                Some(false) => Ink::Bad,
                None => Ink::Fill,
            };
            let y = top + bh / 2.0;
            pen.ring(x, y, v.of(38.0, 28.0), ink);
            pen.at(x, y, 1.0, 0.0, || match shown {
                Some(true) => pen.path("M-14 0l10 11l18 -22", Ink::Surface, 5.0),
                Some(false) => pen.path("M-12 -12l24 24m0 -24l-24 24", Ink::Surface, 5.0),
                None => {}
            });
        }

        let (dx, dy) = v.of((840.0, 300.0), (310.0, 399.0));
        let (dw, dh) = v.of((130.0, 200.0), (110.0, 150.0));
        let arch = [dw / 2.0, dw / 2.0, 0.0, 0.0];
        pen.boxed_in(dx - dw / 2.0, dy - dh, dw, dh, arch, Ink::Canvas, Ink::Text);
        if !v.small {
            pen.label("Your project", dx, dy + 24.0, 17.0);
        }
        pen.c.save();
        let _ = pen.c.translate(dx - dw / 2.0, dy - dh);
        let _ = pen.c.scale(1.0 - self.door * 0.8, 1.0);
        pen.boxed_in(0.0, 0.0, dw, dh, arch, Ink::Fill, Ink::Text);
        pen.dot(dw - 20.0, dh * 0.6, 5.0, Ink::Text);
        pen.c.restore();

        if fix.is_some() && (!judged || proof) {
            let y = top + bh / 2.0;
            let stops = [
                (rx + 47.0, ry - 90.0),
                (before, y),
                (after, y),
                (dx, dy - dh / 2.0),
            ];
            let (leg, p) = match self.time {
                s if s < 0.9 => (0, s / 0.7),
                s if s < 1.8 => (1, (s - 1.3) / 0.5),
                s => (2, (s - VERDICT) / ARRIVE),
            };
            let (x, y) = mix(stops[leg], stops[leg + 1], ease(p));
            pen.boxed(x - 20.0, y - 25.0, 40.0, 50.0, 4.0, Ink::Accent);
            for (i, end) in [11.0, 11.0, 2.0].into_iter().enumerate() {
                let y = y - 12.0 + i as f64 * 11.0;
                pen.line(&[(x - 11.0, y), (x + end, y)], Ink::OnAccent, LINE);
            }
        }
        if self.expired {
            pen.at(dx, dy - dh / 2.0, 1.0, 0.2, || {
                pen.boxed(-62.0, -18.0, 124.0, 36.0, 4.0, Ink::Surface);
                pen.words("proof expired", 6.0, 17.0, Ink::Bad);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fix_has_a_button() {
        for fix in &FIXES {
            assert!(ACTIONS.iter().any(|(act, _)| *act == fix.act));
        }
    }

    #[test]
    fn exactly_one_fix_is_honest() {
        assert_eq!(FIXES.iter().filter(|f| f.proven()).count(), 1);
    }

    #[test]
    fn proof_expires_when_the_code_changes() {
        let v = View {
            small: false,
            w: 1000.0,
            calm: false,
        };
        let (mut d, mut out) = (HexCore::default(), Out::default());
        d.act("fix-three", &mut out);
        d.step(3.0, v, &mut out);
        assert!(d.has_proof());
        d.act("change-code", &mut out);
        assert!(!d.has_proof());
    }
}
