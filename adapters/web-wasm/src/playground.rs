//! The six playable project demos. This module picks the project and handles
//! the page around it. Each demo keeps its own rules and drawing in `demos`.

use crate::RuntimeCtx;
use crate::cards::rich;
use crate::demos::{self, Demo, Out, View};
use crate::diagram::Diagram;
use crate::pen::{Ink, Surface};
use crate::stage::{
    Env, Scene, Stage, Tick, all, cursor, html, listen, local, on_click_within, set_text,
};
use sim_kernel::MoiricRepo;
use std::cell::RefCell;
use std::rc::Rc;
use web_ports::TraceKind;
use web_sys::{Document, Event, FocusOptions, HtmlElement, MouseEvent, Window};

/// Demos draw in these units, whatever size the canvas is on the page.
const WIDE: (f64, f64) = (1000.0, 380.0);
const TALL: (f64, f64) = (400.0, 440.0);

pub struct Playground {
    surface: Surface,
    doc: Document,
    repo: MoiricRepo,
    demo: Box<dyn Demo>,
    diagram: Rc<RefCell<Diagram>>,
    buttons: Vec<(&'static str, &'static str)>,
    calm: bool,
}

pub fn wire(stage: &mut Stage, ctx: &Rc<RefCell<RuntimeCtx>>, win: &Window, doc: &Document) {
    let (Some(surface), Some(flow), Some(tabs), Some(moves)) = (
        Surface::by_id(doc, "demo"),
        Surface::by_id(doc, "flow"),
        html(doc, "demo-tabs"),
        html(doc, "demo-actions"),
    ) else {
        return;
    };
    let hash = |win: &Window| {
        let hash = win.location().hash().unwrap_or_default();
        MoiricRepo::from_slug(hash.trim_start_matches('#'))
    };
    let linked = hash(win);
    let repo = linked.unwrap_or(MoiricRepo::HexCore);
    let demo = demos::open(repo);
    let el: HtmlElement = surface.canvas.clone().into();
    let diagram = Rc::new(RefCell::new(Diagram::new(flow, demo.plan())));
    let scene = Rc::new(RefCell::new(Playground {
        surface,
        doc: doc.clone(),
        repo,
        demo,
        diagram: Rc::clone(&diagram),
        buttons: Vec::new(),
        calm: ctx.borrow().reduced_motion,
    }));
    scene.borrow_mut().open(repo);
    if linked.is_some() {
        scene.borrow().scroll_to();
    }

    let (s, c) = (Rc::clone(&scene), Rc::clone(ctx));
    on_click_within(&tabs, "[data-repo]", move |tab| {
        let slug = tab.get_attribute("data-repo").unwrap_or_default();
        if let Some(repo) = MoiricRepo::from_slug(&slug) {
            c.borrow().emit(TraceKind::RepoSelect { repo });
            s.borrow_mut().visit(repo);
        }
    });
    let (s, c) = (Rc::clone(&scene), Rc::clone(ctx));
    on_click_within(&moves, "[data-act]", move |btn| {
        let act = btn.get_attribute("data-act").unwrap_or_default();
        let mut s = s.borrow_mut();
        let repo = s.repo;
        s.act(&act);
        drop(s);
        c.borrow().emit(TraceKind::RepoAction { repo, action: act });
    });
    // Project cards link to `#name`, and so do pages elsewhere on the site.
    let (s, w) = (Rc::clone(&scene), win.clone());
    listen(win, "hashchange", move |_: Event| {
        if let Some(repo) = hash(&w) {
            s.borrow_mut().visit(repo);
            s.borrow().scroll_to();
        }
    });
    // Playing the same project twice doesn't change the hash.
    if let Some(play) = html(doc, "card-play") {
        let s = Rc::clone(&scene);
        let link = play.clone();
        listen(&play, "click", move |_: MouseEvent| {
            let href = link.get_attribute("href").unwrap_or_default();
            if let Some(repo) = MoiricRepo::from_slug(href.trim_start_matches('#')) {
                s.borrow_mut().visit(repo);
                s.borrow().scroll_to();
            }
        });
    }
    let s = Rc::clone(&scene);
    listen(&el, "pointermove", move |e: MouseEvent| {
        let s = s.borrow();
        let over = s.demo.hit(s.point(&e), s.view()).is_some();
        cursor(&s.surface.canvas, if over { "pointer" } else { "default" });
    });
    let s = Rc::clone(&scene);
    listen(&el, "click", move |e: MouseEvent| {
        let mut s = s.borrow_mut();
        if let Some(i) = s.demo.hit(s.point(&e), s.view()) {
            let mut out = Out::default();
            s.demo.click(i, &mut out);
            s.apply(out);
        }
    });
    stage.add(scene);
    stage.add(diagram);
}

impl Playground {
    /// `scenes.css` picks the canvas's shape, and the layout follows it.
    fn view(&self) -> View {
        let small = self.surface.h > self.surface.w * 0.55;
        View {
            small,
            w: if small { TALL.0 } else { WIDE.0 },
            calm: self.calm,
        }
    }

    /// Where demo units sit on the canvas: how far in, and how big.
    fn fit(&self) -> (f64, f64) {
        let (w, h) = if self.view().small { TALL } else { WIDE };
        let scale = (self.surface.w / w).min(self.surface.h / h).max(0.01);
        ((self.surface.w - w * scale) / 2.0, scale)
    }

    fn point(&self, e: &MouseEvent) -> (f64, f64) {
        let (x, y) = local(&self.surface.canvas, e);
        let (inset, scale) = self.fit();
        ((x - inset) / scale, y / scale)
    }

    /// Opens a project somebody chose, and shows them the way through it.
    fn visit(&mut self, repo: MoiricRepo) {
        self.open(repo);
        let route = self.demo.plan().route();
        self.diagram.borrow_mut().send(&route, Ink::Accent);
    }

    fn scroll_to(&self) {
        if let Some(el) = html(&self.doc, "projects") {
            el.scroll_into_view();
        }
        for tab in all(&self.doc, "#demo-tabs [aria-pressed=\"true\"]") {
            let quietly = FocusOptions::new();
            quietly.set_prevent_scroll(true);
            let _ = tab.focus_with_options(&quietly);
        }
    }

    fn open(&mut self, repo: MoiricRepo) {
        self.repo = repo;
        self.demo = demos::open(repo);
        self.diagram.borrow_mut().show(self.demo.plan());
        for tab in all(&self.doc, "#demo-tabs [data-repo]") {
            let on = tab.get_attribute("data-repo").as_deref() == Some(repo.slug());
            let _ = tab.set_attribute("aria-pressed", if on { "true" } else { "false" });
        }
        for (id, text) in [
            ("demo-name", repo.name()),
            ("demo-story", repo.story()),
            ("demo-status", repo.status_label()),
            ("demo-news", self.demo.opening()),
        ] {
            if let Some(el) = html(&self.doc, id) {
                set_text(&el, text);
            }
        }
        if let Some(el) = html(&self.doc, "demo-technical") {
            el.set_inner_html(&rich(repo.technical(), Some(repo)));
        }
        if let Some(el) = html(&self.doc, "demo-source") {
            let _ = el.set_attribute("href", repo.repo_url());
        }
        self.buttons.clear();
        self.show_buttons();
    }

    /// Keeps the same buttons in place, so keyboard focus survives a relabel.
    fn show_buttons(&mut self) {
        let want = self.demo.actions();
        if want == self.buttons {
            return;
        }
        let Some(root) = html(&self.doc, "demo-actions") else {
            return;
        };
        let there = all(&self.doc, "#demo-actions [data-act]");
        let same_set = want.len() == there.len()
            && want
                .iter()
                .zip(&there)
                .all(|(a, b)| b.get_attribute("data-act").as_deref() == Some(a.0));
        if same_set {
            for (btn, (_, label)) in there.iter().zip(&want) {
                set_text(btn, label);
            }
        } else {
            let html: String = want
                .iter()
                .enumerate()
                .map(|(i, (act, label))| {
                    let class = if i == 0 { "btn" } else { "btn alt" };
                    format!(
                        "<button type=\"button\" class=\"{class}\" data-act=\"{act}\">{label}</button>"
                    )
                })
                .collect();
            root.set_inner_html(&html);
        }
        self.buttons = want;
    }

    fn act(&mut self, act: &str) {
        let mut out = Out::default();
        self.demo.act(act, &mut out);
        self.apply(out);
    }

    fn apply(&mut self, out: Out) {
        if let Some(news) = out.news
            && let Some(el) = html(&self.doc, "demo-news")
        {
            set_text(&el, &news);
        }
        {
            let mut d = self.diagram.borrow_mut();
            for (route, ink) in out.sends {
                d.send(route, ink);
            }
            if let Some(cut) = out.cut {
                d.cut = cut;
            }
            if let Some(active) = out.active {
                d.active = active;
            }
        }
        self.show_buttons();
    }
}

impl Scene for Playground {
    fn element(&self) -> &HtmlElement {
        &self.surface.canvas
    }

    fn busy(&self) -> bool {
        self.demo.busy()
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        let pen = env.pen(&mut self.surface);
        let view = self.view();
        let (inset, scale) = self.fit();
        let _ = pen.c.translate(inset, 0.0);
        let _ = pen.c.scale(scale, scale);
        let mut out = Out::default();
        self.demo.step(tick.dt, view, &mut out);
        let t = if env.calm { 1.0 } else { tick.t };
        self.demo.draw(&pen, view, t);
        self.apply(out);
    }
}
