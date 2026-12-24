#![forbid(unsafe_code)]

mod cards;
mod demos;
mod diagram;
mod fleet;
mod oncall;
mod pen;
mod planet;
mod playground;
mod site_map;
mod skills;
mod stage;
mod terminal;
mod trace;

use sim_kernel::SiteView;
use sim_kernel::rollout::RolloutMode;
use stage::Stage;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_ports::TraceKind;
use web_sys::{Document, Element, HtmlElement, Window};

const THEME_KEY: &str = "theme";

pub struct RuntimeCtx {
    pub win: Window,
    pub doc: Document,
    pub site: SiteView,
    pub trace_id: String,
    pub reduced_motion: bool,
    pub last_ts_ms: f64,
    pub rollout_mode: RolloutMode,
    pub rollout_start_ms: Option<f64>,
    pub last_rollout_sig: String,
    pub last_rollout_message: &'static str,
}

impl RuntimeCtx {
    pub fn is_light(&self) -> bool {
        match self
            .doc
            .get_element_by_id("shell")
            .and_then(|e| e.get_attribute("data-theme"))
        {
            Some(t) => t == "light",
            None => !media_matches(&self.win, "(prefers-color-scheme: dark)"),
        }
    }

    /// The button names the mode it switches to.
    fn apply_theme(&self, theme: &str) {
        if let Some(shell) = self.doc.get_element_by_id("shell") {
            let _ = shell.set_attribute("data-theme", theme);
        }
        if let Ok(Some(meta)) = self.doc.query_selector("meta[name=\"color-scheme\"]") {
            let _ = meta.set_attribute("content", theme);
        }
        self.label_theme_button();
    }

    fn label_theme_button(&self) {
        if let Some(btn) = self.doc.get_element_by_id("btn-theme") {
            btn.set_text_content(Some(if self.is_light() {
                "Dark mode"
            } else {
                "Light mode"
            }));
        }
    }

    pub fn toggle_theme(&mut self) -> &'static str {
        let next = if self.is_light() { "dark" } else { "light" };
        self.apply_theme(next);
        if let Ok(Some(store)) = self.win.local_storage() {
            let _ = store.set_item(THEME_KEY, next);
        }
        trace::emit(
            &self.win,
            &self.trace_id,
            trace::trace_site(self.site == SiteView::Moiric),
            TraceKind::ThemeToggle {
                theme: trace::theme_mode(next == "light"),
            },
        );
        next
    }
}

pub fn el_by_id(doc: &Document, id: &str) -> Option<Element> {
    doc.get_element_by_id(id)
}

pub fn html_by_id(doc: &Document, id: &str) -> Option<HtmlElement> {
    doc.get_element_by_id(id)?.dyn_into().ok()
}

#[wasm_bindgen(start)]
pub fn start() {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let site = doc
        .get_element_by_id("shell")
        .and_then(|e| e.get_attribute("data-site"))
        .map(|s| {
            if s == "moiric" {
                SiteView::Moiric
            } else {
                SiteView::Kennedy
            }
        })
        .unwrap_or(SiteView::Kennedy);

    let reduced_motion = media_matches(&win, "(prefers-reduced-motion: reduce)");

    let ctx = Rc::new(RefCell::new(RuntimeCtx {
        win: win.clone(),
        doc: doc.clone(),
        site,
        trace_id: trace::new_trace_id(),
        reduced_motion,
        last_ts_ms: 0.0,
        rollout_mode: RolloutMode::Staged,
        rollout_start_ms: None,
        last_rollout_sig: String::new(),
        last_rollout_message: "",
    }));

    restore_theme(&ctx.borrow());
    on_click(&ctx, "btn-theme", |c| {
        c.toggle_theme();
    });
    wire_nav_links(&ctx);

    {
        let c = ctx.borrow();
        trace::emit(
            &c.win,
            &c.trace_id,
            trace::trace_site(c.site == SiteView::Moiric),
            TraceKind::PageLoad {
                viewport: trace::viewport_class(&c.win),
                theme: trace::theme_mode(c.is_light()),
                reduced_motion: c.reduced_motion,
            },
        );
    }

    if site == SiteView::Kennedy {
        terminal::wire(&ctx);
        fleet::wire(&ctx);
    }
    let mut stage = Stage::new(win.clone(), doc.clone(), reduced_motion);
    planet::wire(&mut stage, &doc, reduced_motion);
    oncall::wire(&mut stage, &doc);
    playground::wire(&mut stage, &ctx, &win, &doc);
    site_map::wire(&mut stage, &doc);
    skills::wire(&mut stage, &doc);
    cards::wire(&win, &doc);

    if let Some(shell) = el_by_id(&doc, "shell") {
        let _ = shell.class_list().add_1("js");
    }

    start_raf(ctx, stage);
}

/// Runs `action` with the runtime context whenever the element is clicked.
pub fn on_click(
    ctx: &Rc<RefCell<RuntimeCtx>>,
    id: &str,
    mut action: impl FnMut(&mut RuntimeCtx) + 'static,
) {
    let Some(el) = el_by_id(&ctx.borrow().doc, id) else {
        return;
    };
    let ctx_c = Rc::clone(ctx);
    let cb = Closure::<dyn FnMut()>::new(move || action(&mut ctx_c.borrow_mut()));
    let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
}

fn media_matches(win: &Window, query: &str) -> bool {
    win.match_media(query)
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

fn restore_theme(ctx: &RuntimeCtx) {
    let saved = ctx
        .win
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(THEME_KEY).ok().flatten());
    match saved.as_deref() {
        Some(theme @ ("light" | "dark")) => ctx.apply_theme(theme),
        _ => ctx.label_theme_button(),
    }
}

fn wire_nav_links(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();
    let Ok(links) = doc.query_selector_all("a.nlink, nav a") else {
        return;
    };
    for i in 0..links.length() {
        let Some(node) = links.item(i) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<Element>() else {
            continue;
        };
        let raw_href = el.get_attribute("href").unwrap_or_default();
        let target = raw_href
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .chars()
            .take(64)
            .collect::<String>();
        if target.is_empty() {
            continue;
        }
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let c = ctx_c.borrow();
            trace::emit(
                &c.win,
                &c.trace_id,
                trace::trace_site(c.site == SiteView::Moiric),
                TraceKind::NavClick {
                    target: target.clone(),
                },
            );
        });
        let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

type RafSlot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn start_raf(ctx: Rc<RefCell<RuntimeCtx>>, mut stage: Stage) {
    let slot: RafSlot = Rc::new(RefCell::new(None));
    let slot_clone = Rc::clone(&slot);
    let win = ctx.borrow().win.clone();
    let win_tick = win.clone();

    *slot.borrow_mut() = Some(Closure::new(move |ts_ms: f64| {
        let (light, dt) = {
            let mut c = ctx.borrow_mut();
            // A tab coming back from the background shouldn't jump ahead.
            let dt = ((ts_ms - c.last_ts_ms) / 1000.0).clamp(0.0, 0.05);
            c.last_ts_ms = ts_ms;
            if c.site == SiteView::Kennedy {
                fleet::frame(&mut c, ts_ms);
            }
            (c.is_light(), dt)
        };
        stage.frame(light, dt, ts_ms / 1000.0);
        if let Some(cb) = slot_clone.borrow().as_ref() {
            let _ = win_tick.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    if let Some(cb) = slot.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }
}
