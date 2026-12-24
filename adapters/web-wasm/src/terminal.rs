use crate::cards::rich;
use crate::{RuntimeCtx, el_by_id, html_by_id, trace};
use sim_kernel::{MoiricRepo, SiteView};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_ports::{BrainReply, TraceKind};
use web_sys::{
    Headers, HtmlInputElement, KeyboardEvent, Request, RequestInit, RequestMode, Response,
    SubmitEvent,
};

const HELP: &str = "Ask a question in your own words, or type one of these: whoami, experience, skills, projects, contact, resume, theme, clear.";
const OFFLINE: &str =
    "I couldn't get an answer just now. Try again, or email kennedy.rmosoti@gmail.com.";

/// What a line of input means. Only a command typed on its own is a command;
/// everything else is a question, so nothing a visitor types is "unknown".
#[derive(Debug, PartialEq, Eq)]
enum Input<'a> {
    Empty,
    Help,
    Clear,
    Projects,
    Theme,
    Ask(&'a str),
}

impl Input<'_> {
    fn trace_verb(&self) -> &'static str {
        match self {
            Self::Empty | Self::Help => "help",
            Self::Clear => "clear",
            Self::Projects => "repos",
            Self::Theme => "theme",
            Self::Ask(_) => "ask",
        }
    }
}

fn parse(raw: &str) -> Input<'_> {
    let line = raw.trim();
    match line.to_ascii_lowercase().as_str() {
        "" => Input::Empty,
        "help" | "?" | "ask" => Input::Help,
        "clear" => Input::Clear,
        "projects" | "repos" | "ls" => Input::Projects,
        "theme" => Input::Theme,
        _ => match line.split_once(char::is_whitespace) {
            Some((head, rest)) if head.eq_ignore_ascii_case("ask") => Input::Ask(rest.trim()),
            _ => Input::Ask(line),
        },
    }
}

/// Up and down arrows walk through earlier input, like a real shell.
#[derive(Default)]
struct History {
    lines: Vec<String>,
    /// Steps back from the newest line; 0 is the empty prompt.
    back: usize,
}

impl History {
    fn push(&mut self, line: &str) {
        if self.lines.last().is_none_or(|l| l != line) {
            self.lines.push(line.to_owned());
        }
        self.back = 0;
    }

    fn step(&mut self, older: bool) -> &str {
        self.back = if older {
            (self.back + 1).min(self.lines.len())
        } else {
            self.back.saturating_sub(1)
        };
        match self.back {
            0 => "",
            n => &self.lines[self.lines.len() - n],
        }
    }
}

fn input_el(ctx: &RuntimeCtx) -> Option<HtmlInputElement> {
    el_by_id(&ctx.doc, "term-input")?.dyn_into().ok()
}

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();
    let history = Rc::new(RefCell::new(History::default()));

    if let Some(form) = el_by_id(&doc, "term-form") {
        let ctx_c = Rc::clone(ctx);
        let hist = Rc::clone(&history);
        let cb = Closure::<dyn FnMut(SubmitEvent)>::new(move |ev: SubmitEvent| {
            ev.prevent_default();
            let Some(input) = input_el(&ctx_c.borrow()) else {
                return;
            };
            let line = input.value().trim().to_owned();
            input.set_value("");
            if !line.is_empty() {
                hist.borrow_mut().push(&line);
                run_command(&ctx_c, &line);
            }
        });
        let _ = form.add_event_listener_with_callback("submit", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Some(input) = input_el(&ctx.borrow()) {
        let target = input.clone();
        let hist = Rc::clone(&history);
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            let older = match ev.key().as_str() {
                "ArrowUp" => true,
                "ArrowDown" => false,
                _ => return,
            };
            ev.prevent_default();
            target.set_value(hist.borrow_mut().step(older));
        });
        let _ = input.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Ok(chips) = doc.query_selector_all(".term-chip") {
        for i in 0..chips.length() {
            if let Some(el) = chips
                .item(i)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            {
                let cmd = el.get_attribute("data-cmd").unwrap_or_default();
                let ctx_c = Rc::clone(ctx);
                let cb = Closure::<dyn FnMut()>::new(move || run_command(&ctx_c, &cmd));
                let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
    }
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn append_line(ctx: &RuntimeCtx, html: &str, cls: &str) {
    let Some(log) = el_by_id(&ctx.doc, "term-log") else {
        return;
    };
    if let Ok(row) = ctx.doc.create_element("div") {
        row.set_class_name(format!("tline {cls}").trim_end());
        row.set_inner_html(html);
        let _ = log.append_child(&row);
        while log.child_element_count() > 48 {
            let Some(first) = log.first_element_child() else {
                break;
            };
            let _ = log.remove_child(&first);
        }
    }
    if let Some(el) = html_by_id(&ctx.doc, "term-log") {
        el.set_scroll_top(el.scroll_height());
    }
}

fn run_command(ctx: &Rc<RefCell<RuntimeCtx>>, raw: &str) {
    let input = parse(raw);
    {
        let c = ctx.borrow();
        append_line(&c, &format!("$ {}", esc(raw)), "cmd");
        trace::emit(
            &c.win,
            &c.trace_id,
            trace::trace_site(c.site == SiteView::Moiric),
            TraceKind::TerminalCmd {
                verb: input.trace_verb().to_owned(),
            },
        );
    }

    match input {
        Input::Empty | Input::Help => append_line(&ctx.borrow(), HELP, ""),
        Input::Clear => {
            if let Some(log) = el_by_id(&ctx.borrow().doc, "term-log") {
                log.set_inner_html("");
            }
        }
        Input::Projects => {
            let c = ctx.borrow();
            for r in MoiricRepo::ALL {
                append_line(
                    &c,
                    &rich(&format!("{}: {}", r.name(), r.plain_summary()), None),
                    "",
                );
            }
        }
        Input::Theme => {
            let mut c = ctx.borrow_mut();
            let next = c.toggle_theme();
            append_line(&c, &format!("Switched to {next} mode."), "");
        }
        Input::Ask(question) => {
            let ctx = Rc::clone(ctx);
            let question = question.to_owned();
            spawn_local(async move {
                let request = {
                    let c = ctx.borrow();
                    fetch_answer(c.win.clone(), c.trace_id.clone(), question)
                };
                let reply = request.await;
                let c = ctx.borrow();
                match reply {
                    Some(rep) => append_line(&c, &reply_html(&rep), ""),
                    None => append_line(&c, OFFLINE, "warn"),
                }
            });
        }
    }
}

fn reply_html(rep: &BrainReply) -> String {
    let mut html = rich(&rep.answer, None);
    for cite in &rep.citations {
        html.push_str(&format!(
            " <a href=\"{}\">{}</a>",
            esc(&cite.url),
            esc(&cite.title)
        ));
    }
    html
}

async fn fetch_answer(
    win: web_sys::Window,
    trace_id: String,
    question: String,
) -> Option<BrainReply> {
    let body = serde_json::json!({ "question": question }).to_string();
    let headers = Headers::new().ok()?;
    headers.set("Content-Type", "application/json").ok()?;
    headers.set("X-Trace-Id", &trace_id).ok()?;
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_mode(RequestMode::SameOrigin);
    init.set_body(&JsValue::from_str(&body));
    init.set_headers(&headers);

    let req = Request::new_with_str_and_init("/api/ask", &init).ok()?;
    let resp: Response = JsFuture::from(win.fetch_with_request(&req))
        .await
        .ok()?
        .dyn_into()
        .ok()?;
    let text = JsFuture::from(resp.text().ok()?).await.ok()?.as_string()?;
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lone_command_is_a_command() {
        assert_eq!(parse(" Help "), Input::Help);
        assert_eq!(parse("clear"), Input::Clear);
        assert_eq!(parse("repos"), Input::Projects);
        assert_eq!(parse("  "), Input::Empty);
        assert_eq!(
            parse("help me understand your job"),
            Input::Ask("help me understand your job")
        );
    }

    #[test]
    fn anything_else_is_a_question() {
        for line in ["whoami", "focus", "experience", "resume", "contact", "asdf"] {
            assert_eq!(parse(line), Input::Ask(line));
        }
        assert_eq!(parse("ask experience"), Input::Ask("experience"));
        assert_eq!(parse("é"), Input::Ask("é"));
    }

    #[test]
    fn history_walks_back_and_returns_to_an_empty_prompt() {
        let mut h = History::default();
        assert_eq!(h.step(true), "");
        h.push("whoami");
        h.push("skills");
        assert_eq!(h.step(true), "skills");
        assert_eq!(h.step(true), "whoami");
        assert_eq!(h.step(true), "whoami");
        assert_eq!(h.step(false), "skills");
        assert_eq!(h.step(false), "");
    }
}
