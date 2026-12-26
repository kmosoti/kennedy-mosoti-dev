use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Ink, Pen, approach, ease, lerp, pick};

const SETTINGS: usize = 24;

static PLAN: Plan = Plan {
    nodes: &[
        node('l', "Look", "what is there?", 0.0, 0.0),
        node('p', "Plan", "what changed?", 1.0 / 3.0, 0.0),
        node('f', "Fix", "only that", 2.0 / 3.0, 0.0),
        node('c', "Check", "did it work?", 1.0, 0.0),
    ],
    wires: &[('l', 'p'), ('p', 'f'), ('f', 'c')],
    back: Some(('c', 'l')),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Resting,
    Looking,
    Planning,
    Fixing,
    Checking,
}

pub struct Nomos {
    changed: [bool; SETTINGS],
    knob: [f64; SETTINGS],
    plan: Vec<usize>,
    phase: Phase,
    time: f64,
    look_only: bool,
    /// What it last reported without fixing, so it doesn't repeat itself.
    reported: Option<[bool; SETTINGS]>,
}

impl Default for Nomos {
    fn default() -> Self {
        Self {
            changed: [false; SETTINGS],
            knob: [0.0; SETTINGS],
            plan: Vec::new(),
            phase: Phase::Resting,
            time: 0.0,
            look_only: false,
            reported: None,
        }
    }
}

/// Columns, spacing, and the top left of the grid.
fn grid(v: View) -> (usize, f64, f64, f64) {
    v.of((8, 82.0, 172.0, 66.0), (6, 56.0, 32.0, 90.0))
}

impl Nomos {
    fn enter(&mut self, phase: Phase, out: &mut Out) {
        self.phase = phase;
        self.time = 0.0;
        out.active = Some(match phase {
            Phase::Resting => None,
            Phase::Looking => Some('l'),
            Phase::Planning => Some('p'),
            Phase::Fixing => Some('f'),
            Phase::Checking => Some('c'),
        });
    }

    /// Something has changed that it hasn't dealt with or written down yet.
    fn has_work(&self) -> bool {
        self.changed.contains(&true) && self.reported != Some(self.changed)
    }

    fn disturb(&mut self) {
        if self.phase == Phase::Resting {
            self.time = 0.0;
        }
    }
}

impl Demo for Nomos {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        "24 settings, all correct. Click some switches to mess them up."
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        let look = if self.look_only {
            "Let it fix things"
        } else {
            "Only let it look"
        };
        vec![("mess-up", "Mess up a few"), ("look-only", look)]
    }

    fn act(&mut self, act: &str, out: &mut Out) {
        if act == "mess-up" {
            for _ in 0..5 {
                self.changed[pick(SETTINGS)] = true;
            }
            self.disturb();
            out.say("Five people \"just tweaked something\". Watch.");
        } else {
            self.look_only = !self.look_only;
            self.reported = None;
            out.say(if self.look_only {
                "It will tell you what changed, and touch nothing."
            } else {
                "It's allowed to fix things again."
            });
        }
    }

    fn hit(&self, p: (f64, f64), v: View) -> Option<usize> {
        let (cols, step, x, y) = grid(v);
        let (c, r) = ((p.0 - x) / step, (p.1 - y) / step);
        if c < 0.0 || r < 0.0 || c >= cols as f64 {
            return None;
        }
        Some(r as usize * cols + c as usize).filter(|i| *i < SETTINGS)
    }

    fn click(&mut self, i: usize, out: &mut Out) {
        self.changed[i] = !self.changed[i];
        self.disturb();
        out.say(
            "You changed a setting by hand, on a live server. Bold. It will be noticed shortly.",
        );
    }

    fn busy(&self) -> bool {
        let sliding = self.knob.iter().zip(self.changed).any(|(knob, changed)| {
            let to = if changed { 1.0 } else { 0.0 };
            (knob - to).abs() > 0.005
        });
        self.phase != Phase::Resting || sliding || self.has_work()
    }

    fn step(&mut self, dt: f64, _v: View, out: &mut Out) {
        self.time += dt;
        let drifted = self.changed.contains(&true);
        match self.phase {
            Phase::Resting => {
                if self.time > 1.6 && self.has_work() {
                    self.enter(Phase::Looking, out);
                }
            }
            Phase::Looking if self.time > 1.1 => {
                self.plan = (0..SETTINGS).filter(|i| self.changed[*i]).collect();
                out.say(match self.plan.len() {
                    1 => String::from("Found 1 thing that changed."),
                    n => format!("Found {n} things that changed."),
                });
                self.enter(Phase::Planning, out);
            }
            Phase::Planning if self.time > 0.9 => {
                if self.look_only {
                    self.reported = Some(self.changed);
                    out.say("It wrote down what it would fix, and touched nothing.");
                    self.enter(Phase::Resting, out);
                } else {
                    self.enter(Phase::Fixing, out);
                }
            }
            Phase::Fixing => {
                let done = (self.time / 0.9 * self.plan.len() as f64) as usize;
                for i in self.plan.iter().take(done) {
                    self.changed[*i] = false;
                }
                if self.time > 1.1 {
                    self.enter(Phase::Checking, out);
                }
            }
            Phase::Checking if self.time > 0.9 => {
                if !drifted {
                    out.say("Checked again. All 24 match. It will never mention this.");
                }
                self.enter(Phase::Resting, out);
            }
            _ => {}
        }
        for (knob, changed) in self.knob.iter_mut().zip(self.changed) {
            let to = if changed { 1.0 } else { 0.0 };
            *knob = lerp(*knob, to, approach(12.0, dt));
        }
    }

    fn draw(&self, pen: &Pen, v: View, _t: f64) {
        let (cols, step, x0, y0) = grid(v);
        for i in 0..SETTINGS {
            let x = x0 + ((i % cols) as f64 + 0.5) * step;
            let y = y0 + ((i / cols) as f64 + 0.5) * step;
            let marked = self.phase == Phase::Planning && self.plan.contains(&i);
            let grow = if marked { 12.0 } else { 0.0 };
            let (w, h) = (step * 0.34, step * 0.72);
            let ink = if self.knob[i] > 0.5 {
                Ink::Accent
            } else {
                Ink::Fill
            };
            let (bw, bh) = (w + grow, h + grow);
            pen.boxed(x - bw / 2.0, y - bh / 2.0, bw, bh, bw / 2.0, ink);
            let slide = lerp(-1.0, 1.0, self.knob[i]) * (h - w) / 2.0;
            pen.dot(x, y + slide, w / 2.0 - 4.0, ink.text());
        }
        if matches!(self.phase, Phase::Looking | Phase::Checking) {
            let wide = cols as f64 * step;
            let tall = (SETTINGS / cols) as f64 * step;
            let x = x0 + ease(self.time) * wide;
            pen.line(
                &[(x, y0 - 14.0), (x, y0 + tall + 14.0)],
                Ink::AccentLine,
                4.0,
            );
        }
        let title = match self.phase {
            Phase::Resting if self.changed.contains(&true) => "Something is different",
            Phase::Resting => "Everything matches",
            Phase::Looking => "Looking",
            Phase::Planning => "Planning the smallest change",
            Phase::Fixing => "Fixing",
            Phase::Checking => "Checking its own work",
        };
        let y = v.of(38.0, 50.0);
        pen.label(title, v.w / 2.0, y, 20.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: View = View {
        small: false,
        w: 1000.0,
        calm: false,
    };

    fn run(d: &mut Nomos) {
        for _ in 0..200 {
            d.step(0.05, V, &mut Out::default());
        }
    }

    #[test]
    fn puts_changed_settings_back() {
        let mut d = Nomos::default();
        d.click(3, &mut Out::default());
        d.click(20, &mut Out::default());
        run(&mut d);
        assert!(!d.changed.contains(&true));
    }

    #[test]
    fn looking_only_touches_nothing() {
        let mut d = Nomos::default();
        d.act("look-only", &mut Out::default());
        d.click(3, &mut Out::default());
        run(&mut d);
        assert!(d.changed[3]);
        assert_eq!(d.phase, Phase::Resting);
    }

    #[test]
    fn clicks_land_on_the_right_switch() {
        let d = Nomos::default();
        assert_eq!(d.hit((172.0 + 41.0, 66.0 + 41.0), V), Some(0));
        assert_eq!(d.hit((172.0 + 82.0 * 7.5, 66.0 + 82.0 * 2.5), V), Some(23));
        assert_eq!(d.hit((20.0, 100.0), V), None);
    }
}
