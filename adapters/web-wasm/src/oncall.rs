//! Draws the 3am incident and passes the visitor's choices to `sim_kernel::oncall`.

use crate::pen::{Align, Ink, Mouth, Pen, Surface, approach, lerp};
use crate::stage::{Env, Scene, Stage, all, html, listen, on_click_within, set_text};
use sim_kernel::oncall::{Case, MESSAGES_NEEDED, Move, REPLAY, TUBE_SLOTS, clock};
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Document, HtmlElement, MouseEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Running,
    Stuck,
    Draining,
    Finished,
}

/// The job, the tube and the supervisor.
struct Tube {
    job: Job,
    /// Where each waiting message is, counted in slots from the far end.
    messages: Vec<f64>,
    sent: usize,
    wait: f64,
}

impl Tube {
    fn jammed() -> Self {
        Self {
            job: Job::Stuck,
            messages: (0..TUBE_SLOTS).map(|i| i as f64).collect(),
            sent: TUBE_SLOTS,
            wait: 0.0,
        }
    }

    fn restarted() -> Self {
        Self {
            job: Job::Running,
            messages: Vec::new(),
            sent: 0,
            wait: 0.0,
        }
    }

    fn send(&mut self) {
        self.messages.push(TUBE_SLOTS as f64 + 1.0);
        self.sent += 1;
    }

    /// Returns true when a message has just been read.
    fn step(&mut self, dt: f64) -> bool {
        self.wait += dt;
        match self.job {
            Job::Running if self.wait > 0.17 => {
                self.wait = 0.0;
                self.send();
                if self.messages.len() >= TUBE_SLOTS {
                    self.job = Job::Stuck;
                }
                false
            }
            Job::Draining if self.wait > 0.12 => {
                self.wait = 0.0;
                let read = !self.messages.is_empty();
                if read {
                    self.messages.remove(0);
                }
                if self.sent < MESSAGES_NEEDED {
                    self.send();
                } else if self.messages.is_empty() {
                    self.job = Job::Finished;
                }
                read
            }
            _ => false,
        }
    }
}

pub struct OnCall {
    surface: Surface,
    doc: Document,
    case: Case,
    tube: Tube,
    lid: f64,
    shown_min: f64,
    gulp: f64,
    shake: f64,
    solved: bool,
}

pub fn wire(stage: &mut Stage, doc: &Document) {
    let (Some(surface), Some(moves)) = (Surface::by_id(doc, "tube"), html(doc, "moves")) else {
        return;
    };
    let scene = Rc::new(RefCell::new(OnCall {
        surface,
        doc: doc.clone(),
        case: Case::default(),
        tube: Tube::jammed(),
        lid: 1.0,
        shown_min: f64::from(sim_kernel::oncall::START_MIN),
        gulp: 0.0,
        shake: 0.0,
        solved: false,
    }));
    scene.borrow().show_moves();

    let s = Rc::clone(&scene);
    on_click_within(&moves, "[data-move]", move |btn| {
        let slug = btn.get_attribute("data-move").unwrap_or_default();
        if let Some(m) = Move::from_slug(&slug) {
            s.borrow_mut().play(m);
        }
    });
    if let Some(btn) = html(doc, "btn-replay") {
        let s = Rc::clone(&scene);
        listen(&btn, "click", move |_: MouseEvent| s.borrow_mut().replay());
    }
    if let Some(btn) = html(doc, "btn-answer") {
        let s = Rc::clone(&scene);
        listen(&btn, "click", move |_: MouseEvent| {
            let s = s.borrow();
            s.show_answer(true);
            if let Some(answer) = html(&s.doc, "answer") {
                let _ = answer.focus();
            }
        });
    }
    stage.add(scene);
}

impl OnCall {
    fn news(&self, text: &str) {
        if let Some(el) = html(&self.doc, "news") {
            set_text(&el, text);
        }
    }

    fn show_moves(&self) {
        for btn in all(&self.doc, "#moves [data-move]") {
            let slug = btn.get_attribute("data-move").unwrap_or_default();
            let Some(m) = Move::from_slug(&slug) else {
                continue;
            };
            // Not `disabled`, which would throw away keyboard focus.
            let off = if self.case.allowed(m) {
                "false"
            } else {
                "true"
            };
            let _ = btn.set_attribute("aria-disabled", off);
            btn.set_hidden(m == Move::ReadMessages && !self.case.tube_open());
        }
        if let Some(el) = html(&self.doc, "moves") {
            el.set_hidden(self.solved);
        }
    }

    fn show_answer(&self, open: bool) {
        if let Some(el) = html(&self.doc, "answer") {
            let _ = el.class_list().toggle_with_force("open", open);
        }
        if let Some(el) = html(&self.doc, "btn-answer") {
            el.set_hidden(open);
        }
        if let Some(el) = html(&self.doc, "btn-replay") {
            el.set_hidden(!self.solved);
        }
    }

    fn play(&mut self, m: Move) {
        if self.solved || self.tube.job == Job::Draining {
            return;
        }
        let Some(outcome) = self.case.play(m) else {
            return;
        };
        self.news(outcome);
        match m {
            Move::Restart => self.tube = Tube::restarted(),
            Move::BiggerServer => self.shake = 1.0,
            Move::ReadMessages => {
                if self.tube.job == Job::Running {
                    self.tube = Tube::jammed();
                }
                self.tube.job = Job::Draining;
            }
            _ => {}
        }
        self.show_moves();
    }

    fn replay(&mut self) {
        self.case = Case::default();
        self.tube = Tube::jammed();
        self.solved = false;
        self.lid = 1.0;
        self.news(REPLAY);
        self.show_moves();
        self.show_answer(false);
        if let Some(first) = all(&self.doc, "#moves [data-move]").first() {
            let _ = first.focus();
        }
    }

    fn draw(&self, pen: &Pen, calm: bool, t: f64) {
        let (w, h) = (self.surface.w, self.surface.h);
        let small = w < 560.0;
        let pick = |big: f64, little: f64| if small { little } else { big };
        let (bw, bh) = (pick(104.0, 62.0), pick(134.0, 96.0));
        let top = h / 2.0 - bh / 2.0 - 8.0;
        let mid = top + bh / 2.0;
        let left = bw + pick(34.0, 18.0);
        let right = w - left;
        let thick = pick(54.0, 38.0);
        let gap = (right - left - 16.0) / TUBE_SLOTS as f64;
        let stuck = self.tube.job == Job::Stuck;
        let awake = matches!(self.tube.job, Job::Draining | Job::Finished);
        let still = calm || self.tube.job == Job::Finished;
        let bob = if still {
            0.0
        } else {
            (t * if stuck { 1.4 } else { 9.0 }).sin() * if stuck { 1.0 } else { 3.0 }
        };
        let eyes = pick(1.25, 0.9);

        // The job.
        let shake = (t * 60.0).sin() * 4.0 * self.shake;
        let size = if self.case.used(Move::BiggerServer) {
            1.1
        } else {
            1.0
        };
        pen.at(bw / 2.0 + 6.0 + shake, top + bh + bob, size, 0.0, || {
            let _ = pen.c.translate(-bw / 2.0, -bh);
            pen.boxed(0.0, 0.0, bw, bh, 8.0, Ink::Paper);
            let mood = if stuck { Mouth::Sad } else { Mouth::Happy };
            pen.at(bw / 2.0, pick(36.0, 26.0), eyes, 0.0, || {
                pen.eyes(9.0, 3.0, t, Ink::Night);
                pen.at(0.0, 8.0, 1.0, 0.0, || {
                    pen.mouth(mood, 1.2, Ink::Night);
                });
            });
            for i in 0..if small { 3 } else { 5 } {
                let y = pick(70.0, 56.0) + f64::from(i) * 13.0;
                pen.line(&[(12.0, y), (bw - 26.0, y)], Ink::Night, 3.0);
                let lit = calm || (t * 5.0 + f64::from(i)) % 3.0 < 2.0;
                pen.alpha(if stuck || lit { 1.0 } else { 0.3 });
                pen.dot(bw - 14.0, y, 3.5, if stuck { Ink::Bad } else { Ink::Good });
                pen.alpha(1.0);
            }
        });

        // The tube and its messages.
        let ends = [thick / 2.0; 4];
        pen.boxed_in(
            left,
            mid - thick / 2.0,
            right - left,
            thick,
            ends,
            Ink::Panel,
            Ink::Text,
        );
        let mw = pick((gap - 4.0).min(34.0), gap - 1.5);
        let mh = pick(mw * 0.72, 15.0);
        for (i, slot) in self.tube.messages.iter().enumerate() {
            let x = (right - 8.0 - gap / 2.0 - slot * gap).max(left + mw / 2.0);
            let jiggle = if stuck && !calm {
                (t * 3.0 + i as f64).sin() * 1.2
            } else {
                0.0
            };
            let ink = if stuck { Ink::Coral } else { Ink::Duck };
            pen.letter(x, mid + jiggle, mw, mh, ink);
        }
        if self.lid > 0.01 {
            let lift = -(1.0 - self.lid) * 120.0;
            pen.alpha(self.lid);
            pen.boxed_in(
                left,
                mid - thick / 2.0 - 3.0 + lift,
                right - left,
                thick + 6.0,
                [thick / 2.0; 4],
                Ink::Line,
                Ink::Text,
            );
            let note = if small {
                "Not opened yet"
            } else {
                "Nobody has looked in here"
            };
            let x = (left + right) / 2.0;
            pen.label(note, x, mid + 6.0 + lift, pick(20.0, 16.0));
            pen.alpha(1.0);
        }

        // The supervisor.
        let sx = w - bw - 3.0;
        pen.boxed(sx, top, bw, bh, bw / 2.0, Ink::Duck);
        pen.at(sx + bw / 2.0, top + pick(54.0, 40.0), eyes, 0.0, || {
            if awake {
                pen.eyes(9.0, 3.0, t, Ink::Night);
            } else {
                pen.closed_eyes(9.0, 4.0, Ink::Night);
            }
            let mouth = if awake && self.gulp < 0.4 {
                Mouth::Happy
            } else {
                Mouth::Oh
            };
            pen.at(0.0, 9.0, 1.0, 0.0, || pen.mouth(mouth, 1.2, Ink::Night));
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
                pen.label("z", w - 14.0 - p * 6.0, top + 10.0 - p * 28.0, 18.0);
            }
            pen.alpha(1.0);
        }

        let size = pick(16.0, 14.0);
        let say = |s: &str, x: f64, al: Align| {
            pen.text(s, x, h - 8.0, size, 600, Ink::Muted, al);
        };
        say("The job", 4.0, Align::Left);
        say("The supervisor", w - 4.0, Align::Right);
        if !small {
            say("Messages", (left + right) / 2.0, Align::Center);
        }
    }
}

impl Scene for OnCall {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn frame(&mut self, env: &Env, dt: f64, t: f64) {
        if self.tube.step(dt) {
            self.gulp = 1.0;
        }
        for (i, slot) in self.tube.messages.iter_mut().enumerate() {
            *slot = lerp(*slot, i as f64, approach(9.0, dt));
        }
        if self.tube.job == Job::Finished && !self.solved {
            self.solved = true;
            self.news(&self.case.verdict());
            self.show_moves();
            self.show_answer(true);
        }
        self.gulp = (self.gulp - dt * 5.0).max(0.0);
        self.shake = (self.shake - dt * 1.5).max(0.0);
        let lid = if self.case.tube_open() { 0.0 } else { 1.0 };
        self.lid = lerp(self.lid, lid, approach(5.0, dt));

        let now = f64::from(self.case.clock_min);
        self.shown_min = lerp(self.shown_min, now, approach(5.0, dt));
        if (now - self.shown_min).abs() < 0.4 {
            self.shown_min = now;
        }
        if let Some(el) = html(&self.doc, "clock") {
            set_text(&el, &clock(self.shown_min as u32));
        }

        let pen = env.night_pen(&mut self.surface);
        self.draw(&pen, env.calm, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tube: &mut Tube, seconds: u32) {
        for _ in 0..seconds * 20 {
            tube.step(0.05);
        }
    }

    #[test]
    fn a_restart_jams_again_at_the_same_place() {
        let mut tube = Tube::restarted();
        run(&mut tube, 10);
        assert_eq!(tube.job, Job::Stuck);
        assert_eq!(tube.messages.len(), TUBE_SLOTS);
    }

    #[test]
    fn reading_the_messages_lets_the_job_finish() {
        let mut tube = Tube::jammed();
        tube.job = Job::Draining;
        run(&mut tube, 20);
        assert_eq!(tube.job, Job::Finished);
        assert_eq!(tube.sent, MESSAGES_NEEDED);
    }
}
