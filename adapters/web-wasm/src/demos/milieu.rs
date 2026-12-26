use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Align, Ink, LINE, Mouth, Part, Pen, approach, lerp};

const REQUESTS: [&str; 5] = [
    "Rename four files",
    "Delete the whole test folder",
    "Order a second duck",
    "Tidy the code nobody dares touch",
    "Email everyone about it",
];

static PLAN: Plan = Plan {
    nodes: &[
        node('h', "HexCore", "makes the rules", 0.0, 0.5),
        node('m', "Milieu", "shows you", 0.5, 0.5),
        node('t', "Terminal", "review here", 1.0, 0.0),
        node('w', "Web page", "or here", 1.0, 1.0),
    ],
    wires: &[('h', 'm'), ('m', 't'), ('m', 'w')],
    back: None,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Robot {
    #[default]
    Asking,
    ToldToWait,
    Leaving,
    Returning,
}

#[derive(Default)]
pub struct Milieu {
    request: usize,
    robot: Robot,
    gate: f64,
    /// How far the robot is from where it waits.
    x: f64,
}

fn waiting_at(v: View) -> f64 {
    v.of(330.0, 110.0)
}

impl Milieu {
    fn at_the_gate(&self) -> bool {
        matches!(self.robot, Robot::Asking | Robot::ToldToWait)
    }

    fn gate_goal(&self) -> f64 {
        if self.robot == Robot::Leaving {
            1.0
        } else {
            0.0
        }
    }
}

impl Demo for Milieu {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        "The robot wants to do something. It can't get past you."
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("approve", "Approve it"),
            ("wait", "Make it wait"),
            ("next", "Hear another request"),
        ]
    }

    fn act(&mut self, act: &str, out: &mut Out) {
        if !self.at_the_gate() {
            return;
        }
        match act {
            "approve" => {
                self.robot = Robot::Leaving;
                out.say("Approved. Off it goes.");
                out.send("wmh", Ink::Good);
            }
            "wait" => {
                self.robot = Robot::ToldToWait;
                out.say("It waits. There's no way around the gate, however politely it asks.");
            }
            _ => {
                self.robot = Robot::Asking;
                self.request += 1;
                out.say("A new request. Still your call.");
                out.send("hmt", Ink::Accent);
            }
        }
    }

    fn busy(&self) -> bool {
        !self.at_the_gate() || (self.gate - self.gate_goal()).abs() > 0.005
    }

    fn step(&mut self, dt: f64, v: View, out: &mut Out) {
        self.gate = lerp(self.gate, self.gate_goal(), approach(6.0, dt));
        let speed = v.of(330.0, 190.0) * dt;
        match self.robot {
            Robot::Leaving if self.gate > 0.6 => {
                self.x += speed;
                if waiting_at(v) + self.x > v.w + 60.0 {
                    self.x = -waiting_at(v) - 60.0;
                    self.request += 1;
                    self.robot = Robot::Returning;
                    out.send("hmt", Ink::Accent);
                }
            }
            Robot::Returning => {
                self.x = (self.x + speed).min(0.0);
                if self.x == 0.0 {
                    self.robot = Robot::Asking;
                    out.say("It's back, with another idea.");
                }
            }
            _ => {}
        }
    }

    fn draw(&self, pen: &Pen, v: View, t: f64) {
        let ground = v.of(320.0, 370.0);
        let gate = v.of(560.0, 250.0);
        let home = waiting_at(v);
        let floor = [(20.0, ground + 1.0), (v.w - 20.0, ground + 1.0)];
        pen.line(&floor, Ink::Text, LINE);
        let trundle = if self.at_the_gate() || v.calm {
            0.0
        } else {
            -(t * 12.0).sin().abs() * 5.0
        };
        pen.at(
            home + self.x,
            ground + trundle,
            v.of(1.4, 1.05),
            0.0,
            || {
                if self.robot == Robot::ToldToWait {
                    pen.robot(Mouth::Flat, t, 0.0);
                } else {
                    pen.robot(Mouth::Happy, t, 0.8 + (t * 3.0).sin() * 0.2);
                }
            },
        );

        pen.boxed(gate - 13.0, ground - 96.0, 26.0, 97.0, 4.0, Ink::Surface);
        pen.at(gate, ground - 80.0, 1.0, -self.gate * 1.25, || {
            let (long, step) = v.of((200.0, 46.0), (120.0, 27.0));
            pen.boxed(0.0, -8.0, long, 16.0, 8.0, Ink::Surface);
            for i in 0..4 {
                let x = 22.0 + f64::from(i) * step;
                pen.line(&[(x, -4.0), (x - 5.0, 4.0)], Ink::Text, 5.0);
            }
        });
        let light = if self.robot == Robot::Leaving {
            Ink::Good
        } else {
            Ink::Bad
        };
        pen.ring(gate, ground - 112.0, 12.0, light);

        if self.at_the_gate() {
            let (w, h) = v.of((340.0, 84.0), (320.0, 86.0));
            let x = home + v.of(50.0, 75.0);
            let y = v.of(38.0, 40.0);
            pen.boxed(x - w / 2.0, y, w, h, 8.0, Ink::Surface);
            pen.at(x - v.of(30.0, 60.0), y + h - 1.0, 1.0, 0.0, || {
                pen.art(&[Part::Fill(Ink::Surface, "M0 0l6 26l22 -26")]);
            });
            let ask = "Can I do this?";
            pen.note(
                ask,
                x,
                y + 31.0,
                v.of(15.0, 17.0),
                Ink::Muted,
                Align::Center,
            );
            let request = REQUESTS[self.request % REQUESTS.len()];
            let size = v.of(20.0, 18.0);
            pen.label(request, x, y + 60.0, size);
        }

        let duck = v.of(860.0, 340.0);
        let passing = self.robot == Robot::Leaving && home + self.x > duck - 90.0;
        if !passing {
            pen.at(duck, ground - v.of(46.0, 36.0), v.of(0.8, 0.6), 0.0, || {
                pen.duck(Ink::Duck);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_passes_the_gate_without_approval() {
        let v = View {
            small: false,
            w: 1000.0,
            calm: false,
        };
        let (mut d, mut out) = (Milieu::default(), Out::default());
        for act in ["wait", "next", "wait"] {
            d.act(act, &mut out);
            for _ in 0..200 {
                d.step(0.05, v, &mut out);
            }
            assert_eq!(d.x, 0.0);
        }
        d.act("approve", &mut out);
        for _ in 0..20 {
            d.step(0.05, v, &mut out);
        }
        assert!(d.x > 0.0);
    }
}
