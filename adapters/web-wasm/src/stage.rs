//! Runs every canvas scene from one animation clock, and only while it is on
//! screen.

use crate::pen::{Palette, Paths, Pen, Surface};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, convert::FromWasmAbi};
use web_sys::{Document, Element, HtmlElement, MouseEvent, Window};

pub struct Env {
    pub win: Window,
    pub doc: Document,
    /// The visitor asked for reduced motion.
    pub calm: bool,
    palette: Palette,
    /// The 3am section is dark in both themes.
    night: Palette,
    paths: Paths,
}

impl Env {
    pub fn pen<'a>(&'a self, surface: &mut Surface) -> Pen<'a> {
        surface.begin(&self.win, &self.palette, &self.paths)
    }

    pub fn night_pen<'a>(&'a self, surface: &mut Surface) -> Pen<'a> {
        surface.begin(&self.win, &self.night, &self.paths)
    }
}

pub trait Scene {
    fn element(&self) -> &HtmlElement;
    /// `dt` and `t` are in seconds.
    fn frame(&mut self, env: &Env, dt: f64, t: f64);
}

pub struct Stage {
    env: Env,
    light: Option<bool>,
    scenes: Vec<Rc<RefCell<dyn Scene>>>,
}

impl Stage {
    pub fn new(win: Window, doc: Document, calm: bool) -> Self {
        Self {
            env: Env {
                win,
                doc,
                calm,
                palette: Palette::default(),
                night: Palette::default(),
                paths: Paths::default(),
            },
            light: None,
            scenes: Vec::new(),
        }
    }

    pub fn add(&mut self, scene: Rc<RefCell<dyn Scene>>) {
        self.scenes.push(scene);
    }

    pub fn frame(&mut self, light: bool, dt: f64, t: f64) {
        if self.light != Some(light) {
            self.light = Some(light);
            if let Some(shell) = html(&self.env.doc, "shell") {
                self.env.palette = Palette::read(&self.env.win, &self.env.doc, &shell);
            }
            if let Some(night) = html(&self.env.doc, "frozen-rebuilds") {
                self.env.night = Palette::read(&self.env.win, &self.env.doc, &night);
            }
        }
        let view_h = self
            .env
            .win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);
        // Measure everything before anything draws, so layout runs once.
        let visible: Vec<_> = self
            .scenes
            .iter()
            .filter(|s| {
                let r = s.borrow().element().get_bounding_client_rect();
                r.bottom() > -40.0 && r.top() < view_h + 40.0 && r.width() > 0.0
            })
            .cloned()
            .collect();
        for scene in visible {
            scene.borrow_mut().frame(&self.env, dt, t);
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

pub fn target_of(e: &web_sys::Event) -> Option<Element> {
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
