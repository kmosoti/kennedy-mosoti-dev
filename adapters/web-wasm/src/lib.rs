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
mod theme;
mod trace;

use sim_kernel::SiteView;
use stage::{Clock, Stage, all, listen};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_ports::TraceKind;
use web_sys::{Document, MouseEvent, Window};

pub struct RuntimeCtx {
    pub win: Window,
    pub doc: Document,
    pub site: SiteView,
    pub trace_id: String,
    pub reduced_motion: bool,
    pub clock: Rc<Clock>,
}

impl RuntimeCtx {
    pub fn emit(&self, kind: TraceKind) {
        let site = trace::trace_site(self.site == SiteView::Moiric);
        trace::emit(&self.win, &self.trace_id, site, kind);
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let Some(shell) = doc.get_element_by_id("shell") else {
        return;
    };
    let site = if shell.get_attribute("data-site").as_deref() == Some("moiric") {
        SiteView::Moiric
    } else {
        SiteView::Kennedy
    };
    let reduced_motion = win
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let clock = Clock::new(win.clone());
    let ctx = Rc::new(RefCell::new(RuntimeCtx {
        win: win.clone(),
        doc: doc.clone(),
        site,
        trace_id: trace::new_trace_id(),
        reduced_motion,
        clock: Rc::clone(&clock),
    }));

    theme::wire(&ctx);
    wire_nav_links(&ctx);
    ctx.borrow().emit(TraceKind::PageLoad {
        viewport: trace::viewport_class(&win),
        theme: trace::theme_mode(theme::is_light(&doc)),
        reduced_motion,
    });

    if site == SiteView::Kennedy {
        terminal::wire(&ctx);
    }
    let mut stage = Stage::new(win.clone(), doc.clone(), reduced_motion);
    planet::wire(&mut stage, &doc, reduced_motion);
    oncall::wire(&mut stage, &doc);
    fleet::wire(&mut stage, &doc);
    playground::wire(&mut stage, &ctx, &win, &doc);
    site_map::wire(&mut stage, &doc);
    skills::wire(&mut stage, &doc);
    cards::wire(&win, &doc);

    clock.run(stage);
    let _ = shell.class_list().add_1("js");

    // Canvases are drawn once, so words drawn before the fonts arrive need
    // drawing again.
    if let Ok(ready) = doc.fonts().ready() {
        spawn_local(async move {
            if JsFuture::from(ready).await.is_ok() {
                clock.repaint();
            }
        });
    }
}

fn wire_nav_links(ctx: &Rc<RefCell<RuntimeCtx>>) {
    for link in all(&ctx.borrow().doc, "nav a") {
        let href = link.get_attribute("href").unwrap_or_default();
        let page = href.split(['?', '#']).next().unwrap_or_default();
        let target: String = page.chars().take(64).collect();
        if target.is_empty() {
            continue;
        }
        let ctx = Rc::clone(ctx);
        listen(&link, "click", move |_: MouseEvent| {
            ctx.borrow().emit(TraceKind::NavClick {
                target: target.clone(),
            });
        });
    }
}
