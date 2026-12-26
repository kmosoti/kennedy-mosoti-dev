//! The 3am incident. Passes the visitor's choices to `sim_kernel::oncall`, and
//! plays out what happens in the tube.

mod draw;

use crate::pen::{Surface, approach, lerp};
use crate::stage::{Env, Scene, Stage, Tick, all, html, listen, on_click_within, set_text};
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
            let off = if self.case.allowed(m) && !self.solved {
                "false"
            } else {
                "true"
            };
            let _ = btn.set_attribute("aria-disabled", off);
            btn.set_hidden(m == Move::ReadMessages && !self.case.tube_open());
        }
    }

    fn show_answer(&self, open: bool) {
        for (id, hidden) in [
            ("answer", !open),
            ("btn-answer", open),
            ("btn-replay", !self.solved),
        ] {
            if let Some(el) = html(&self.doc, id) {
                el.set_hidden(hidden);
            }
        }
    }

    fn lid_goal(&self) -> f64 {
        if self.case.tube_open() { 0.0 } else { 1.0 }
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
}

impl Scene for OnCall {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn busy(&self) -> bool {
        let settled = self
            .tube
            .messages
            .iter()
            .enumerate()
            .all(|(i, slot)| (slot - i as f64).abs() < 0.01);
        matches!(self.tube.job, Job::Running | Job::Draining)
            || !settled
            || self.gulp > 0.0
            || self.shake > 0.0
            || (self.lid - self.lid_goal()).abs() > 0.01
            || self.shown_min != f64::from(self.case.clock_min)
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        let dt = tick.dt;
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
        self.lid = lerp(self.lid, self.lid_goal(), approach(5.0, dt));

        let now = f64::from(self.case.clock_min);
        self.shown_min = lerp(self.shown_min, now, approach(5.0, dt));
        if (now - self.shown_min).abs() < 0.4 {
            self.shown_min = now;
        }
        if let Some(el) = html(&self.doc, "clock") {
            set_text(&el, &clock(self.shown_min as u32));
        }

        let pen = env.pen(&mut self.surface);
        self.draw(&pen, env.calm, tick.t);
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
