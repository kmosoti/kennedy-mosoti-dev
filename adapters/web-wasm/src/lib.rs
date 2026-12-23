#![forbid(unsafe_code)]

mod dom_render;
mod kennedy_anim;
mod moiric_console;
mod terminal;
mod trace;

use sim_kernel::{CoreInput, EffectCommand, SimState, SiteView, step};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_ports::TraceKind;
use web_sys::{Document, Element, HtmlElement, Window};

pub struct RuntimeCtx {
    pub win: Window,
    pub doc: Document,
    pub state: SimState,
    pub trace_id: String,
    pub reduced_motion: bool,
    pub last_ts_ms: f64,
    pub ev_en: u32,
    pub ev_lines: Vec<String>,
    pub last_fleet_status: String,
    pub last_topo_sig: String,
    pub last_moiric_sig: String,
    pub moiric_packets: Vec<dom_render::PacketRef>,
    pub topo_packets: Vec<dom_render::PacketRef>,
    pub last_utc_sec: u64,
}

impl RuntimeCtx {
    pub fn dispatch(&mut self, input: CoreInput) -> Vec<EffectCommand> {
        step(&mut self.state, input)
    }

    pub fn is_light(&self) -> bool {
        self.doc
            .get_element_by_id("shell")
            .and_then(|e| e.get_attribute("data-theme"))
            .is_some_and(|t| t == "light")
    }

    pub fn toggle_theme(&mut self) -> &'static str {
        let next = if self.is_light() { "dark" } else { "light" };
        if let Some(shell) = self.doc.get_element_by_id("shell") {
            let _ = shell.set_attribute("data-theme", next);
        }
        if let Ok(Some(meta)) = self.doc.query_selector("meta[name=\"color-scheme\"]") {
            let _ = meta.set_attribute("content", next);
        }
        if let Some(btn) = self.doc.get_element_by_id("btn-theme") {
            btn.set_text_content(Some(if next == "dark" { "Dark" } else { "Light" }));
        }
        self.last_topo_sig.clear();
        self.last_moiric_sig.clear();
        trace::emit(
            &self.win,
            &self.trace_id,
            trace::trace_site(self.state.site == SiteView::Moiric),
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

    let reduced_motion = win
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());

    let state = SimState {
        site,
        ..SimState::default()
    };

    let ctx = Rc::new(RefCell::new(RuntimeCtx {
        win: win.clone(),
        doc: doc.clone(),
        state,
        trace_id: trace::new_trace_id(),
        reduced_motion,
        last_ts_ms: 0.0,
        ev_en: 0,
        ev_lines: Vec::new(),
        last_fleet_status: String::new(),
        last_topo_sig: String::new(),
        last_moiric_sig: String::new(),
        moiric_packets: Vec::new(),
        topo_packets: Vec::new(),
        last_utc_sec: 0,
    }));

    wire_theme_button(&ctx);
    wire_nav_links(&ctx);

    {
        let c = ctx.borrow();
        trace::emit(
            &c.win,
            &c.trace_id,
            trace::trace_site(c.state.site == SiteView::Moiric),
            TraceKind::PageLoad {
                viewport: trace::viewport_class(&c.win),
                theme: trace::theme_mode(c.is_light()),
                reduced_motion: c.reduced_motion,
            },
        );
    }

    if site == SiteView::Kennedy {
        terminal::wire(&ctx);
        kennedy_anim::wire(&ctx);
    } else {
        moiric_console::wire(&ctx);
    }

    if let Some(hud) = el_by_id(&doc, "wasm-hud") {
        hud.set_text_content(Some("online"));
    }

    start_raf(ctx);
}

fn wire_theme_button(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();
    let Some(btn) = el_by_id(&doc, "btn-theme") else {
        return;
    };
    let ctx_c = Rc::clone(ctx);
    let cb = Closure::<dyn FnMut()>::new(move || {
        ctx_c.borrow_mut().toggle_theme();
    });
    let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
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
                trace::trace_site(c.state.site == SiteView::Moiric),
                TraceKind::NavClick {
                    target: target.clone(),
                },
            );
        });
        let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn update_utc_clock(ctx: &mut RuntimeCtx) {
    let ms = js_sys::Date::now();
    let sec = (ms / 1000.0) as u64;
    if sec == ctx.last_utc_sec {
        return;
    }
    ctx.last_utc_sec = sec;
    if let Some(el) = el_by_id(&ctx.doc, "utc") {
        let day_sec = sec % 86_400;
        let h = day_sec / 3_600;
        let m = (day_sec % 3_600) / 60;
        let s = day_sec % 60;
        el.set_text_content(Some(&format!("{h:02}:{m:02}:{s:02}")));
    }
}

type RafSlot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn start_raf(ctx: Rc<RefCell<RuntimeCtx>>) {
    let slot: RafSlot = Rc::new(RefCell::new(None));
    let slot_clone = Rc::clone(&slot);
    let ctx_tick = Rc::clone(&ctx);

    *slot.borrow_mut() = Some(Closure::new(move |ts_ms: f64| {
        {
            let mut c = ctx_tick.borrow_mut();
            let dt_ms = if c.last_ts_ms > 0.0 {
                (ts_ms - c.last_ts_ms).clamp(0.0, 80.0) as u32
            } else {
                16
            };
            c.last_ts_ms = ts_ms;
            let now_ms = ts_ms.max(0.0) as u64;
            let eff_dt = if c.reduced_motion { 0 } else { dt_ms };
            let eff_t = if c.reduced_motion {
                12.0
            } else {
                ts_ms / 1000.0
            };

            let fx = c.dispatch(CoreInput::Tick {
                dt_ms: eff_dt,
                now_ms,
            });
            update_utc_clock(&mut c);

            let eff_now_ms = if c.reduced_motion { 10_000 } else { now_ms };
            match c.state.site {
                SiteView::Kennedy => kennedy_anim::frame(&mut c, eff_t, eff_now_ms),
                SiteView::Moiric => moiric_console::frame(&mut c, eff_t, &fx),
            }
        }

        let win = ctx_tick.borrow().win.clone();
        if let Some(cb) = slot_clone.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    let win = ctx.borrow().win.clone();
    if let Some(cb) = slot.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }
}
