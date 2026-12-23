use crate::dom_render::{esc, scroll_log_bottom};
use crate::{RuntimeCtx, el_by_id, trace};
use sim_kernel::{CoreInput, EffectCommand, MoiricRepo, RepoAction, SiteView};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_ports::{BrainReply, TraceKind};
use web_sys::{
    Headers, HtmlInputElement, Request, RequestInit, RequestMode, Response, SubmitEvent,
};

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();

    if let Some(form) = el_by_id(&doc, "term-form") {
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut(SubmitEvent)>::new(move |ev: SubmitEvent| {
            ev.prevent_default();
            let input_val = {
                let c = ctx_c.borrow();
                c.doc
                    .get_element_by_id("term-input")
                    .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
                    .map(|inp| {
                        let v = inp.value();
                        inp.set_value("");
                        v
                    })
                    .unwrap_or_default()
            };
            let trimmed = input_val.trim().to_string();
            if !trimmed.is_empty() {
                run_command(&ctx_c, &trimmed);
            }
        });
        let _ = form.add_event_listener_with_callback("submit", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Ok(chips) = doc.query_selector_all(".term-chip") {
        for i in 0..chips.length() {
            if let Some(node) = chips.item(i)
                && let Ok(el) = node.dyn_into::<web_sys::Element>()
            {
                let cmd = el.get_attribute("data-cmd").unwrap_or_default();
                let ctx_c = Rc::clone(ctx);
                let cb = Closure::<dyn FnMut()>::new(move || {
                    run_command(&ctx_c, &cmd);
                });
                let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
    }
}

fn append_line(ctx: &RuntimeCtx, html: &str, cls: &str) {
    let Some(log) = el_by_id(&ctx.doc, "term-log") else {
        return;
    };
    if let Ok(row) = ctx.doc.create_element("div") {
        row.set_class_name(&format!("tline {cls}"));
        row.set_inner_html(html);
        let _ = log.append_child(&row);
        while log.child_element_count() > 48 {
            if let Some(first) = log.first_element_child() {
                let _ = log.remove_child(&first);
            } else {
                break;
            }
        }
    }
    scroll_log_bottom(ctx, "term-log");
}

pub fn run_command(ctx: &Rc<RefCell<RuntimeCtx>>, raw: &str) {
    let lower = raw.to_ascii_lowercase();
    {
        let c = ctx.borrow();
        append_line(&c, &format!("kennedy@mosoti.dev:~$ {}", esc(raw)), "cmd");
    }

    let parts: Vec<&str> = raw.split_whitespace().collect();
    let head = parts
        .first()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let trace_verb = match head.as_str() {
        "help" | "clear" | "repos" | "status" | "drain" | "replay" | "trace" | "enforce"
        | "cut-link" | "theme" | "ask" => head.as_str(),
        _ if lower.contains("explain") || raw.contains('?') || parts.len() > 1 => "ask",
        _ => "unknown",
    };
    {
        let c = ctx.borrow();
        trace::emit(
            &c.win,
            &c.trace_id,
            trace::trace_site(c.state.site == SiteView::Moiric),
            TraceKind::TerminalCmd {
                verb: trace_verb.to_owned(),
            },
        );
    }

    match head.as_str() {
        "help" => {
            let c = ctx.borrow();
            append_line(
                &c,
                "commands: help · status · repos · drain · replay · trace · enforce · cut-link · theme · clear · ask &lt;question&gt;",
                "out",
            );
        }
        "clear" => {
            let c = ctx.borrow();
            if let Some(log) = el_by_id(&c.doc, "term-log") {
                log.set_inner_html("");
            }
        }
        "repos" => {
            let c = ctx.borrow();
            for r in MoiricRepo::ALL {
                append_line(
                    &c,
                    &format!(
                        "{} · {} · <a class=\"tl\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">source</a>",
                        r.name(),
                        r.status_label(),
                        r.repo_url()
                    ),
                    "ok",
                );
            }
        }
        "status" => {
            let c = ctx.borrow();
            let s = &c.state;
            let drain_label = if s.drain { "on" } else { "off" };
            append_line(
                &c,
                &format!(
                    "drain {drain_label} · pipe {:.0}% · ledger #{} ({})",
                    s.pipe_fill * 100.0,
                    s.ledger_seq,
                    &s.ledger_prev[..6.min(s.ledger_prev.len())]
                ),
                "ok",
            );
        }
        "drain" => {
            let mut c = ctx.borrow_mut();
            c.dispatch(CoreInput::ToggleDrain);
            let on = c.state.drain;
            if let Some(btn) = el_by_id(&c.doc, "btn-drain") {
                let _ = btn.set_attribute("aria-pressed", if on { "true" } else { "false" });
                btn.set_text_content(Some(if on {
                    "Simulate stall: turn pipe drain off"
                } else {
                    "Simulate fix: turn pipe drain on"
                }));
            }
            append_line(
                &c,
                if on {
                    "pipe drain enabled · bounded I/O · child exits 0"
                } else {
                    "pipe drain disabled · unread buffer will fill and stall"
                },
                if on { "ok" } else { "warn" },
            );
        }
        "replay" => {
            let mut c = ctx.borrow_mut();
            let now = c.win.performance().map(|p| p.now() as u64).unwrap_or(0);
            c.dispatch(CoreInput::ReplayTopo { now_ms: now });
            c.last_topo_sig.clear();
            append_line(&c, "replayed scale-out animation", "ok");
        }
        "trace" | "enforce" | "cut-link" => {
            let action = match head.as_str() {
                "trace" => RepoAction::NomosTrace,
                "enforce" => RepoAction::NomosEnforce,
                _ => RepoAction::FabricToggleLink,
            };
            let mut c = ctx.borrow_mut();
            let fx = c.dispatch(CoreInput::Action(action));
            for cmd in fx {
                let EffectCommand::LedgerAppended(entry) = cmd;
                append_line(
                    &c,
                    &format!(
                        "#{:04} {} {}",
                        entry.seq,
                        &entry.hash[..6],
                        esc(&entry.message)
                    ),
                    "ok",
                );
            }
        }
        "theme" => {
            let mut c = ctx.borrow_mut();
            let next = c.toggle_theme();
            append_line(&c, &format!("theme switched to {next}"), "ok");
        }
        "ask" => {
            let q = if raw.len() > 3 { raw[3..].trim() } else { "" }.to_string();
            fetch_ask(Rc::clone(ctx), q);
        }
        _ if lower.contains("explain") || raw.contains('?') || parts.len() > 1 => {
            fetch_ask(Rc::clone(ctx), raw.to_string());
        }
        _ => {
            let c = ctx.borrow();
            append_line(
                &c,
                &format!(
                    "unknown command '{}' · try 'help' or 'ask &lt;query&gt;'",
                    esc(raw)
                ),
                "warn",
            );
        }
    }
}

fn fetch_ask(ctx: Rc<RefCell<RuntimeCtx>>, question: String) {
    spawn_local(async move {
        let (win, trace_id) = {
            let c = ctx.borrow();
            (c.win.clone(), c.trace_id.clone())
        };
        let body = serde_json::json!({ "question": question }).to_string();
        let init = RequestInit::new();
        init.set_method("POST");
        init.set_mode(RequestMode::SameOrigin);
        init.set_body(&JsValue::from_str(&body));
        let Ok(headers) = Headers::new() else {
            return;
        };
        let _ = headers.set("Content-Type", "application/json");
        let _ = headers.set("X-Trace-Id", &trace_id);
        init.set_headers(&headers);

        let Ok(req) = Request::new_with_str_and_init("/api/ask", &init) else {
            return;
        };
        let resp_val = match JsFuture::from(win.fetch_with_request(&req)).await {
            Ok(v) => v,
            Err(_) => {
                append_line(&ctx.borrow(), "could not reach /api/ask", "warn");
                return;
            }
        };
        let Ok(resp) = resp_val.dyn_into::<Response>() else {
            return;
        };
        let Ok(text_prom) = resp.text() else {
            return;
        };
        let Ok(text_val) = JsFuture::from(text_prom).await else {
            return;
        };
        let Some(txt) = text_val.as_string() else {
            return;
        };
        let c = ctx.borrow();
        match serde_json::from_str::<BrainReply>(&txt) {
            Ok(rep) => {
                let cites = rep
                    .citations
                    .iter()
                    .map(|ci| {
                        format!(
                            " <a class=\"tl\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a>",
                            esc(&ci.url),
                            esc(&ci.id)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("");
                append_line(&c, &format!("{}{cites}", esc(&rep.answer)), "ok");
            }
            Err(_) => append_line(&c, "unexpected response from /api/ask", "warn"),
        }
    });
}
