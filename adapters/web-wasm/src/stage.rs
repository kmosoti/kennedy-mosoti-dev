//! Runs every canvas scene from one clock.
//!
//! Nothing moves without a cause. A scene runs while a visitor is with it,
//! while something they set off is still playing out, and for a moment when the
//! page opens. Otherwise its last frame stays put, and once every scene on
//! screen is still the clock stops too.

use crate::pen::{Palette, Paths, Pen, Surface};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, convert::FromWasmAbi};
use web_sys::{Document, Element, Event, HtmlElement, MouseEvent, Window};

/// How long a scene carries on after a tap, a click or a key press.
const LINGER_MS: f64 = 6_000.0;
/// The longest step a scene is asked to take, in seconds. A tab coming back
/// from the background shouldn't jump ahead.
const LONGEST_STEP: f64 = 0.05;

pub struct Env {
    pub win: Window,
    pub doc: Document,
    /// The visitor asked for reduced motion.
    pub calm: bool,
    /// Goes up when the theme or the fonts change, so scenes know to redraw.
    pub look: u32,
    /// This frame is about to be left on screen.
    last: bool,
    palette: Palette,
    paths: Paths,
}

impl Env {
    pub fn pen<'a>(&'a self, surface: &mut Surface) -> Pen<'a> {
        surface.begin(&self.win, &self.palette, &self.paths, self.last)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tick {
    /// Seconds since the last frame.
    pub dt: f64,
    /// Seconds this scene has spent running.
    pub t: f64,
    /// A visitor is pointing at the scene or has just used it, or the page has
    /// only just opened.
    pub company: bool,
}

pub trait Scene {
    fn element(&self) -> &HtmlElement;
    /// Whether something the visitor set off is still playing out.
    fn busy(&self) -> bool;
    fn frame(&mut self, env: &Env, tick: Tick);
    /// Seconds to run for when the page opens.
    fn opening(&self) -> f64 {
        0.0
    }
}

#[derive(Default)]
struct Company {
    near: Cell<bool>,
    until_ms: Cell<f64>,
}

struct Act {
    scene: Rc<RefCell<dyn Scene>>,
    company: Rc<Company>,
    clock: f64,
    opening: f64,
    /// The size and look it was last drawn with, and whether it was moving.
    drawn: Option<(f64, f64, f64, u32, bool)>,
}

pub struct Stage {
    env: Env,
    acts: Vec<Act>,
}

impl Stage {
    pub fn new(win: Window, doc: Document, calm: bool) -> Self {
        Self {
            env: Env {
                win,
                doc,
                calm,
                look: 0,
                last: false,
                palette: Palette::default(),
                paths: Paths::default(),
            },
            acts: Vec::new(),
        }
    }

    /// Adds a scene. It has company whenever a visitor is inside the
    /// `data-zone` element around it.
    pub fn add(&mut self, scene: Rc<RefCell<dyn Scene>>) {
        let company = Rc::new(Company::default());
        let zone = scene.borrow().element().closest("[data-zone]");
        if let Ok(Some(zone)) = zone {
            for (kind, near) in [("pointerenter", true), ("pointerleave", false)] {
                let c = Rc::clone(&company);
                listen(&zone, kind, move |_: Event| c.near.set(near));
            }
            for kind in ["pointerdown", "click", "focusin"] {
                let c = Rc::clone(&company);
                listen(&zone, kind, move |e: Event| {
                    c.until_ms.set(e.time_stamp() + LINGER_MS);
                });
            }
        }
        let opening = if self.env.calm {
            0.0
        } else {
            scene.borrow().opening()
        };
        self.acts.push(Act {
            scene,
            company,
            clock: 0.0,
            opening,
            drawn: None,
        });
    }

    /// Draws what needs drawing, and says whether anything is still moving.
    fn frame(&mut self, repaint: bool, dt: f64, now_ms: f64) -> bool {
        let env = &mut self.env;
        if repaint {
            env.palette = Palette::read(&env.win, &env.doc);
            env.look += 1;
        }
        let view_h = env
            .win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);
        let dpr = env.win.device_pixel_ratio();
        // Measure everything before anything draws, so layout runs once.
        let sizes: Vec<_> = self
            .acts
            .iter()
            .map(|act| {
                let r = act.scene.borrow().element().get_bounding_client_rect();
                let seen = r.bottom() > -40.0 && r.top() < view_h + 40.0 && r.width() > 0.0;
                seen.then(|| (r.width(), r.height()))
            })
            .collect();
        let mut moving = false;
        for (act, size) in self.acts.iter_mut().zip(sizes) {
            let Some((w, h)) = size else {
                // It may change out of sight, so draw it afresh when it's back.
                act.drawn = None;
                continue;
            };
            let company =
                act.company.near.get() || now_ms < act.company.until_ms.get() || act.opening > 0.0;
            let awake = company || act.scene.borrow().busy();
            let look = Some((w, h, dpr, env.look, awake));
            if awake || act.drawn != look {
                let dt = if awake { dt } else { 0.0 };
                act.clock += dt;
                act.opening -= dt;
                let tick = Tick {
                    dt,
                    t: act.clock,
                    company,
                };
                env.last = !awake;
                act.scene.borrow_mut().frame(env, tick);
                act.drawn = look;
            }
            moving |= awake;
        }
        moving
    }
}

type OnFrame = Closure<dyn FnMut(f64)>;

/// The page's animation clock. It stops when nothing is moving, and anything a
/// visitor does starts it again.
pub struct Clock {
    win: Window,
    tick: RefCell<Option<OnFrame>>,
    running: Cell<bool>,
    repaint: Cell<bool>,
    last_ms: Cell<Option<f64>>,
}

impl Clock {
    pub fn new(win: Window) -> Rc<Self> {
        Rc::new(Self {
            win,
            tick: RefCell::new(None),
            running: Cell::new(false),
            repaint: Cell::new(true),
            last_ms: Cell::new(None),
        })
    }

    pub fn run(self: &Rc<Self>, mut stage: Stage) {
        let clock = Rc::clone(self);
        *self.tick.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            let dt = clock.last_ms.replace(Some(now_ms)).map_or(0.0, |last| {
                ((now_ms - last) / 1000.0).clamp(0.0, LONGEST_STEP)
            });
            if stage.frame(clock.repaint.take(), dt, now_ms) {
                clock.request();
            } else {
                clock.running.set(false);
            }
        }));
        for kind in [
            "pointermove",
            "pointerdown",
            "pointerup",
            "click",
            "keydown",
            "focusin",
            "scroll",
            "resize",
            "hashchange",
        ] {
            let clock = Rc::clone(self);
            listen(&self.win, kind, move |_: Event| clock.wake());
        }
        self.wake();
    }

    pub fn wake(&self) {
        if self.tick.borrow().is_some() && !self.running.replace(true) {
            self.last_ms.set(None);
            self.request();
        }
    }

    /// Redraws everything, for a new theme or new fonts.
    pub fn repaint(&self) {
        self.repaint.set(true);
        self.wake();
    }

    fn request(&self) {
        if let Some(cb) = self.tick.borrow().as_ref() {
            let _ = self
                .win
                .request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }
}

pub fn html(doc: &Document, id: &str) -> Option<HtmlElement> {
    doc.get_element_by_id(id)?.dyn_into().ok()
}

pub fn all(doc: &Document, selector: &str) -> Vec<HtmlElement> {
    let Ok(list) = doc.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into().ok())
        .collect()
}

/// Listens for the life of the page.
pub fn listen<E: FromWasmAbi + 'static>(
    target: &web_sys::EventTarget,
    kind: &str,
    f: impl FnMut(E) + 'static,
) {
    let cb = Closure::<dyn FnMut(E)>::new(f);
    let _ = target.add_event_listener_with_callback(kind, cb.as_ref().unchecked_ref());
    cb.forget();
}

/// Runs `f` with the matching ancestor of whatever was clicked in `root`.
pub fn on_click_within(root: &HtmlElement, selector: &'static str, f: impl Fn(Element) + 'static) {
    listen(root, "click", move |e: MouseEvent| {
        if let Some(hit) = target_of(&e).and_then(|el| el.closest(selector).ok().flatten()) {
            f(hit);
        }
    });
}

pub fn target_of(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}

/// Where the pointer is, in CSS pixels from the element's top left.
pub fn local(el: &HtmlElement, e: &MouseEvent) -> (f64, f64) {
    let r = el.get_bounding_client_rect();
    (
        f64::from(e.client_x()) - r.left(),
        f64::from(e.client_y()) - r.top(),
    )
}

pub fn cursor(el: &HtmlElement, name: &str) {
    let _ = el.style().set_property("cursor", name);
}

/// Changes an element's text only when it differs, so screen readers aren't
/// told the same thing twice.
pub fn set_text(el: &HtmlElement, text: &str) {
    if el.text_content().as_deref() != Some(text) {
        el.set_text_content(Some(text));
    }
}
