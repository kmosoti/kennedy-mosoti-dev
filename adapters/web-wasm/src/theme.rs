//! Switches between night and paper, and remembers the choice in a cookie so
//! the server can send the right page next time.

use crate::stage::{html, listen};
use crate::{RuntimeCtx, trace};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_ports::TraceKind;
use web_sys::{Document, Event, HtmlDocument, MouseEvent};

const A_YEAR_SECS: u32 = 31_536_000;

pub fn is_light(doc: &Document) -> bool {
    doc.document_element()
        .and_then(|root| root.get_attribute("data-theme"))
        .as_deref()
        == Some("light")
}

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    if let Some(btn) = html(&ctx.borrow().doc, "btn-theme") {
        let ctx = Rc::clone(ctx);
        listen(&btn, "click", move |_: MouseEvent| {
            toggle(&ctx.borrow());
        });
    }
    // The back button can bring a page back exactly as it was left, which may
    // be before the theme was changed on another one.
    let (win, ctx) = (ctx.borrow().win.clone(), Rc::clone(ctx));
    listen(&win, "pageshow", move |_: Event| {
        let ctx = ctx.borrow();
        let light = remembered_light(&ctx.doc);
        if light != is_light(&ctx.doc) {
            apply(&ctx.doc, light);
            ctx.clock.repaint();
        }
    });
}

/// Changes the theme and returns the new one's name.
pub fn toggle(ctx: &RuntimeCtx) -> &'static str {
    let light = !is_light(&ctx.doc);
    remember(&ctx.doc, light);
    let (doc, clock) = (ctx.doc.clone(), Rc::clone(&ctx.clock));
    let change = move || {
        apply(&doc, light);
        clock.repaint();
    };
    if ctx.reduced_motion {
        change();
    } else {
        crossfade(&ctx.doc, change);
    }
    ctx.emit(TraceKind::ThemeToggle {
        theme: trace::theme_mode(light),
    });
    name(light)
}

fn name(light: bool) -> &'static str {
    if light { "light" } else { "dark" }
}

fn apply(doc: &Document, light: bool) {
    if let Some(root) = doc.document_element() {
        let _ = root.set_attribute("data-theme", name(light));
    }
    if let Ok(Some(meta)) = doc.query_selector("meta[name=\"color-scheme\"]") {
        let _ = meta.set_attribute("content", name(light));
    }
    if let Some(btn) = doc.get_element_by_id("btn-theme") {
        let _ = btn.set_attribute("aria-pressed", if light { "true" } else { "false" });
    }
}

/// Fades between the two looks where the browser has view transitions, and
/// switches straight over where it doesn't.
fn crossfade(doc: &Document, change: impl FnOnce() + 'static) {
    let start = js_sys::Reflect::get(doc, &JsValue::from_str("startViewTransition"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    match start {
        Some(start) => {
            let _ = start.call1(doc, &Closure::once_into_js(change));
        }
        None => change(),
    }
}

fn remember(doc: &Document, light: bool) {
    if let Some(doc) = doc.dyn_ref::<HtmlDocument>() {
        let name = name(light);
        let cookie = format!("theme={name}; Path=/; Max-Age={A_YEAR_SECS}; SameSite=Lax");
        let _ = doc.set_cookie(&cookie);
    }
}

fn remembered_light(doc: &Document) -> bool {
    doc.dyn_ref::<HtmlDocument>()
        .and_then(|doc| doc.cookie().ok())
        .is_some_and(|all| all.split(';').any(|pair| pair.trim() == "theme=light"))
}
