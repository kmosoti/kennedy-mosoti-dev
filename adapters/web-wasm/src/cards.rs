//! Any project named in the text opens a card about it. Without WASM the same
//! names are plain links to the project page.

use crate::stage::{html, listen, target_of};
use sim_kernel::{MoiricRepo, Piece, mentions};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, Node, PointerEvent,
    Window,
};

/// Turns prose into HTML with a card link on each project name but `skip`.
pub fn rich(text: &str, skip: Option<MoiricRepo>) -> String {
    mentions(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(s) => crate::terminal::esc(s),
            Piece::Project(r) if Some(r) == skip => r.name().to_owned(),
            Piece::Project(r) => format!(
                "<a class=\"pj\" href=\"/moiric#{0}\" data-card=\"{0}\">{1}</a>",
                r.slug(),
                r.name()
            ),
        })
        .collect()
}

struct Card {
    win: Window,
    doc: Document,
    el: HtmlElement,
    from: Option<HtmlElement>,
    pinned: bool,
    /// The last thing pressed was a key.
    typed: bool,
    timer: Option<i32>,
}

impl Card {
    fn cancel(&mut self) {
        if let Some(id) = self.timer.take() {
            self.win.clear_timeout_with_handle(id);
        }
    }

    fn hide(&mut self) {
        self.cancel();
        self.el.set_hidden(true);
        self.from = None;
        self.pinned = false;
    }

    fn show(&mut self, link: HtmlElement, pinned: bool) {
        self.cancel();
        let slug = link.get_attribute("data-card").unwrap_or_default();
        let Some(repo) = MoiricRepo::from_slug(&slug) else {
            return;
        };
        self.pinned = pinned;
        for (id, text) in [
            ("card-name", repo.name()),
            ("card-tag", repo.tagline()),
            ("card-story", repo.story()),
        ] {
            if let Some(el) = html(&self.doc, id) {
                el.set_text_content(Some(text));
            }
        }
        for (id, href) in [
            ("card-source", repo.repo_url().to_owned()),
            ("card-play", format!("#{}", repo.slug())),
        ] {
            if let Some(el) = html(&self.doc, id) {
                let _ = el.set_attribute("href", &href);
            }
        }
        let _ = self.el.set_attribute("aria-label", repo.name());
        self.el.set_hidden(false);
        self.place(&link);
        self.from = Some(link);
    }

    /// Below the link if there is room, otherwise above it.
    fn place(&self, link: &HtmlElement) {
        let Some(root) = self.doc.document_element() else {
            return;
        };
        let r = link.get_bounding_client_rect();
        let (w, h) = (
            f64::from(self.el.offset_width()),
            f64::from(self.el.offset_height()),
        );
        let (page_w, page_h) = (
            f64::from(root.client_width()),
            f64::from(root.client_height()),
        );
        let left = (r.left() + r.width() / 2.0 - w / 2.0)
            .min(page_w - w - 12.0)
            .max(12.0);
        let fits = r.bottom() + h + 12.0 < page_h || r.top() < h + 12.0;
        let top = if fits {
            r.bottom() + 8.0
        } else {
            r.top() - h - 8.0
        };
        let (sx, sy) = (
            self.win.page_x_offset().unwrap_or(0.0),
            self.win.page_y_offset().unwrap_or(0.0),
        );
        let style = self.el.style();
        let _ = style.set_property("left", &format!("{}px", left + sx));
        let _ = style.set_property("top", &format!("{}px", top + sy));
    }

    fn holds(&self, el: Option<&Element>) -> bool {
        self.el.contains(el.map(AsRef::<Node>::as_ref))
    }
}

fn link_at(el: Option<&Element>) -> Option<HtmlElement> {
    el?.closest("[data-card]").ok()??.dyn_into().ok()
}

fn after(card: &Rc<RefCell<Card>>, ms: i32, f: impl FnOnce(&mut Card) + 'static) {
    let c = Rc::clone(card);
    let cb = Closure::once_into_js(move || {
        let mut c = c.borrow_mut();
        c.timer = None;
        f(&mut c);
    });
    let mut c = card.borrow_mut();
    c.cancel();
    c.timer = c
        .win
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms)
        .ok();
}

pub fn wire(win: &Window, doc: &Document) {
    let Some(el) = html(doc, "card") else {
        return;
    };
    let card = Rc::new(RefCell::new(Card {
        win: win.clone(),
        doc: doc.clone(),
        el: el.clone(),
        from: None,
        pinned: false,
        typed: false,
        timer: None,
    }));

    let c = Rc::clone(&card);
    listen(doc, "pointerover", move |e: PointerEvent| {
        if e.pointer_type() != "mouse" {
            return;
        }
        let target = target_of(&e);
        if let Some(link) = link_at(target.as_ref()) {
            if !c.borrow().pinned {
                after(&c, 130, move |card| card.show(link, false));
            }
        } else if c.borrow().holds(target.as_ref()) {
            c.borrow_mut().cancel();
        } else if !c.borrow().pinned {
            after(&c, 220, Card::hide);
        }
    });
    let c = Rc::clone(&card);
    listen(doc, "click", move |e: MouseEvent| {
        // Leave new-tab clicks to the browser.
        if e.ctrl_key() || e.meta_key() || e.shift_key() {
            return;
        }
        let target = target_of(&e);
        if let Some(link) = link_at(target.as_ref()) {
            e.prevent_default();
            let same = {
                let c = c.borrow();
                c.pinned && c.from.as_ref() == Some(&link)
            };
            if same {
                c.borrow_mut().hide();
                return;
            }
            c.borrow_mut().show(link, true);
            // Someone using the keyboard continues inside the card. A click
            // from a key has a count of 0, except in Firefox, where Enter on a
            // link counts as 1.
            let by_key = e.detail() == 0 || c.borrow().typed;
            if by_key && let Some(first) = html(&c.borrow().doc, "card-source") {
                let _ = first.focus();
            }
        } else if !c.borrow().holds(target.as_ref()) {
            c.borrow_mut().hide();
        }
    });
    let c = Rc::clone(&card);
    listen(doc, "pointerdown", move |_: PointerEvent| {
        c.borrow_mut().typed = false;
    });
    let c = Rc::clone(&card);
    listen(doc, "keydown", move |e: KeyboardEvent| {
        c.borrow_mut().typed = true;
        if e.key() == "Escape" && c.borrow().from.is_some() {
            let from = c.borrow().from.clone();
            c.borrow_mut().hide();
            if let Some(from) = from {
                let _ = from.focus();
            }
        }
    });
    let c = Rc::clone(&card);
    listen(&el, "focusout", move |e: FocusEvent| {
        let next = e
            .related_target()
            .and_then(|t| t.dyn_into::<Element>().ok());
        // Hiding the card moves focus too, so it may already be busy.
        if next.is_some()
            && let Ok(mut c) = c.try_borrow_mut()
            && !c.holds(next.as_ref())
        {
            c.hide();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names_become_links_and_the_rest_is_escaped() {
        let html = rich("Nomos & <b>", None);
        assert!(html.contains("href=\"/moiric#nomos\""));
        assert!(html.ends_with(" &amp; &lt;b&gt;"));
        assert_eq!(rich("Nomos", Some(MoiricRepo::Nomos)), "Nomos");
    }
}
