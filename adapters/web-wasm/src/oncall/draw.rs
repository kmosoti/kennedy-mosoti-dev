//! Draws the job, the tube of messages, and the supervisor.

use super::{Job, OnCall};
use crate::pen::{Align, Ink, LINE, Mouth, Pen};
use sim_kernel::oncall::{Move, TUBE_SLOTS};

/// Below this width everything is drawn smaller.
const NARROW: f64 = 560.0;

/// Where things go at the canvas's current size.
struct Layout {
    small: bool,
    w: f64,
    /// The size of the job, and of the supervisor.
    bw: f64,
    bh: f64,
    top: f64,
    mid: f64,
    /// The two ends of the tube.
    left: f64,
    right: f64,
    thick: f64,
}

impl Layout {
    fn pick(&self, big: f64, little: f64) -> f64 {
        if self.small { little } else { big }
    }
}

impl OnCall {
    fn layout(&self) -> Layout {
        let (w, h) = (self.surface.w, self.surface.h);
        let small = w < NARROW;
        let (bw, bh, margin, gap, thick) = if small {
            (60.0, 96.0, 12.0, 14.0, 38.0)
        } else {
            (104.0, 134.0, 32.0, 32.0, 54.0)
        };
        let top = ((h - bh) / 2.0 - 8.0).round();
        Layout {
            small,
            w,
            bw,
            bh,
            top,
            mid: top + bh / 2.0,
            left: margin + bw + gap,
            right: w - margin - bw - gap,
            thick,
        }
    }

    pub(super) fn draw(&self, pen: &Pen, calm: bool, t: f64) {
        let l = self.layout();
        self.draw_job(pen, &l, calm, t);
        self.draw_tube(pen, &l, calm, t);
        self.draw_supervisor(pen, &l, calm, t);

        let size = l.pick(16.0, 14.0);
        let y = l.top + l.bh + 32.0;
        let edge = l.left - l.bw - l.pick(32.0, 14.0);
        let say = |s: &str, x: f64, al: Align| {
            pen.text(s, x, y, size, 600, Ink::Muted, al);
        };
        if l.small {
            say("The job", edge, Align::Left);
            say("The supervisor", l.w - edge, Align::Right);
        } else {
            say("The job", edge + l.bw / 2.0, Align::Center);
            say("Messages", (l.left + l.right) / 2.0, Align::Center);
            say("The supervisor", l.w - edge - l.bw / 2.0, Align::Center);
        }
    }

    fn draw_job(&self, pen: &Pen, l: &Layout, calm: bool, t: f64) {
        let stuck = self.tube.job == Job::Stuck;
        let bob = if calm || matches!(self.tube.job, Job::Stuck | Job::Finished) {
            0.0
        } else {
            (t * 9.0).sin() * 3.0
        };
        let shake = (t * 60.0).sin() * 4.0 * self.shake;
        let size = if self.case.used(Move::BiggerServer) {
            1.1
        } else {
            1.0
        };
        let (bw, bh) = (l.bw, l.bh);
        let x = l.left - l.pick(32.0, 14.0) - bw / 2.0;
        pen.at(x + shake, l.top + bh + bob, size, 0.0, || {
            let _ = pen.c.translate(-bw / 2.0, -bh);
            pen.boxed(0.0, 0.0, bw, bh, 8.0, Ink::Surface);
            let mood = if stuck { Mouth::Sad } else { Mouth::Happy };
            pen.at(bw / 2.0, l.pick(36.0, 26.0), l.pick(1.25, 0.9), 0.0, || {
                pen.eyes(9.0, 3.0, t, Ink::Text);
                pen.at(0.0, 8.0, 1.0, 0.0, || pen.mouth(mood, 1.2, Ink::Text));
            });
            for i in 0..if l.small { 3 } else { 5 } {
                let y = l.pick(70.0, 56.0) + f64::from(i) * 13.0;
                pen.line(&[(12.0, y), (bw - 26.0, y)], Ink::Text, LINE);
                pen.dot(bw - 14.0, y, 3.0, if stuck { Ink::Bad } else { Ink::Good });
            }
        });
    }

    fn draw_tube(&self, pen: &Pen, l: &Layout, calm: bool, t: f64) {
        let (long, round) = (l.right - l.left, [l.thick / 2.0; 4]);
        let y = l.mid - l.thick / 2.0;
        pen.boxed_in(l.left, y, long, l.thick, round, Ink::Surface, Ink::Text);
        // Letters slide in behind the edge of the tube.
        pen.c.save();
        pen.trace_box(
            l.left + 1.0,
            y + 1.0,
            long - 2.0,
            l.thick - 2.0,
            [l.thick; 4],
        );
        pen.c.clip();
        let gap = (long - 16.0) / TUBE_SLOTS as f64;
        let mw = if l.small {
            gap - 1.5
        } else {
            (gap - 4.0).min(34.0)
        };
        let mh = l.pick(mw * 0.72, 15.0);
        let stuck = self.tube.job == Job::Stuck;
        let ink = if stuck { Ink::Fill } else { Ink::Accent };
        for (i, slot) in self.tube.messages.iter().enumerate() {
            let x = l.right - 8.0 - gap / 2.0 - slot * gap;
            let jostle = if stuck && !calm {
                (t * 3.0 + i as f64).sin() * 1.2
            } else {
                0.0
            };
            pen.letter(x, l.mid + jostle, mw, mh, ink);
        }
        pen.c.restore();
        if self.lid > 0.01 {
            let lift = -(1.0 - self.lid) * 120.0;
            pen.alpha(self.lid);
            let (y, tall) = (y - 3.0 + lift, l.thick + 6.0);
            pen.boxed_in(l.left, y, long, tall, round, Ink::Fill, Ink::Text);
            let note = if l.small {
                "Not opened yet"
            } else {
                "Nobody has looked in here"
            };
            let x = (l.left + l.right) / 2.0;
            pen.label(note, x, l.mid + 6.0 + lift, l.pick(18.0, 15.0));
            pen.alpha(1.0);
        }
    }

    fn draw_supervisor(&self, pen: &Pen, l: &Layout, calm: bool, t: f64) {
        let awake = matches!(self.tube.job, Job::Draining | Job::Finished);
        let (body, ink) = if awake {
            (Ink::Accent, Ink::OnAccent)
        } else {
            (Ink::Fill, Ink::Text)
        };
        let x = l.right + l.pick(32.0, 14.0);
        let round = [l.bw / 2.0; 4];
        pen.boxed_in(x, l.top, l.bw, l.bh, round, body, ink);
        let (cx, cy) = (x + l.bw / 2.0, l.top + l.pick(54.0, 40.0));
        pen.at(cx, cy, l.pick(1.25, 0.9), 0.0, || {
            if awake {
                pen.eyes(9.0, 3.0, t, ink);
            } else {
                pen.closed_eyes(9.0, 4.0, ink);
            }
            let mouth = if awake && self.gulp < 0.4 {
                Mouth::Happy
            } else {
                Mouth::Oh
            };
            pen.at(0.0, 9.0, 1.0, 0.0, || pen.mouth(mouth, 1.2, ink));
        });
        if !awake {
            for i in 0..3 {
                let shift = f64::from(i) / 3.0;
                let p = if calm {
                    shift
                } else {
                    (t * 0.35 + shift).fract()
                };
                pen.alpha(1.0 - p);
                pen.label("z", cx + l.bw / 2.0 - p * 6.0, l.top + 6.0 - p * 28.0, 18.0);
            }
            pen.alpha(1.0);
        }
    }
}
