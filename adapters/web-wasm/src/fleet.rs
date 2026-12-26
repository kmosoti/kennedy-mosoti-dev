//! The 3,000-server rollout demo.

use crate::pen::{Ink, Surface};
use crate::stage::{Env, Scene, Stage, Tick, html, listen, set_text};
use sim_kernel::rollout::{FLEET, RolloutFrame, RolloutMode, ServerState, rollout_frame};
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::{Document, HtmlElement, MouseEvent};

pub struct Fleet {
    surface: Surface,
    doc: Document,
    mode: RolloutMode,
    /// Milliseconds into the rollout, once someone has started one.
    elapsed: Option<f64>,
}

pub fn wire(stage: &mut Stage, doc: &Document) {
    let Some(surface) = Surface::by_id(doc, "fleet") else {
        return;
    };
    let fleet = Rc::new(RefCell::new(Fleet {
        surface,
        doc: doc.clone(),
        mode: RolloutMode::Staged,
        elapsed: None,
    }));
    for (id, mode) in [
        ("btn-staged", RolloutMode::Staged),
        ("btn-at-once", RolloutMode::AllAtOnce),
    ] {
        if let Some(btn) = html(doc, id) {
            let f = Rc::clone(&fleet);
            listen(&btn, "click", move |_: MouseEvent| {
                let mut f = f.borrow_mut();
                f.mode = mode;
                f.elapsed = Some(0.0);
            });
        }
    }
    stage.add(fleet);
}

impl Fleet {
    fn now(&self) -> RolloutFrame {
        rollout_frame(self.mode, self.elapsed.unwrap_or(0.0) as u64)
    }

    /// `scenes.css` decides how many squares go across, because it also has to
    /// reserve the height.
    fn across(&self, env: &Env) -> u32 {
        env.win
            .get_computed_style(&self.surface.canvas)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("--across").ok())
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(100)
    }

    fn report(&self, f: RolloutFrame) {
        if let Some(el) = html(&self.doc, "fstat") {
            set_text(&el, f.message);
        }
        if let Some(demo) = html(&self.doc, "rollout") {
            let state = if f.state == ServerState::Broken {
                "broken"
            } else {
                "ok"
            };
            let _ = demo.set_attribute("data-state", state);
        }
    }
}

impl Scene for Fleet {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn busy(&self) -> bool {
        self.elapsed.is_some() && !self.now().finished
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        if let Some(ms) = self.elapsed.as_mut() {
            *ms += if env.calm { 1e9 } else { tick.dt * 1000.0 };
        }
        let f = self.now();
        self.report(f);

        let across = self.across(env);
        let pen = env.pen(&mut self.surface);
        // Whole device pixels, so every square and every gap is the same.
        let dpr = env.win.device_pixel_ratio().clamp(1.0, 2.0);
        let step = (self.surface.w * dpr / f64::from(across)).floor().max(2.0) / dpr;
        let size = (step * dpr * 0.75).round() / dpr;
        let rows = FLEET.div_ceil(across);
        let margin = |room: f64, squares: u32| {
            let taken = step * f64::from(squares) - (step - size);
            ((room - taken).max(0.0) * dpr / 2.0).floor() / dpr
        };
        let left = margin(self.surface.w, across);
        let top = margin(self.surface.h, rows);
        let reached = match f.state {
            ServerState::Updating => Ink::AccentLine,
            ServerState::Broken => Ink::Bad,
            ServerState::Healthy => Ink::Good,
        };
        for (ink, from, to) in [(reached, 0, f.count), (Ink::Fill, f.count, FLEET)] {
            pen.fill(ink);
            pen.c.begin_path();
            for i in from..to {
                let (col, row) = (f64::from(i % across), f64::from(i / across));
                pen.c.rect(left + col * step, top + row * step, size, size);
            }
            pen.c.fill();
        }
    }
}
