use crate::dom_render::{animate_packets, palette, render_graph_svg, render_tier1_html};
use crate::{RuntimeCtx, el_by_id};
use sim_kernel::{CoreInput, specs};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const FLEET_N: usize = 1200;

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();

    if let Some(btn) = el_by_id(&doc, "btn-drain") {
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut c = ctx_c.borrow_mut();
            c.dispatch(CoreInput::ToggleDrain);
            let on = c.state.drain;
            if let Some(b) = el_by_id(&c.doc, "btn-drain") {
                let _ = b.set_attribute("aria-pressed", if on { "true" } else { "false" });
                b.set_text_content(Some(if on {
                    "Simulate stall: turn pipe drain off"
                } else {
                    "Simulate fix: turn pipe drain on"
                }));
            }
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Some(btn) = el_by_id(&doc, "btn-replay-topo") {
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut c = ctx_c.borrow_mut();
            let now = c.win.performance().map(|p| p.now() as u64).unwrap_or(0);
            c.dispatch(CoreInput::ReplayTopo { now_ms: now });
            c.last_topo_sig.clear();
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    let win = ctx.borrow().win.clone();
    let ctx_s = Rc::clone(ctx);
    let sc = Closure::<dyn FnMut()>::new(move || {
        update_scroll_traj(&ctx_s.borrow());
    });
    let _ = win.add_event_listener_with_callback("scroll", sc.as_ref().unchecked_ref());
    sc.forget();
    update_scroll_traj(&ctx.borrow());
}

pub fn frame(ctx: &mut RuntimeCtx, t_sec: f64, now_ms: u64) {
    draw_fleet(ctx, t_sec);

    if let Some(pipe_mount) = el_by_id(&ctx.doc, "mount-pipe") {
        let p_spec = specs::pipe_spec(&ctx.state);
        pipe_mount.set_inner_html(&render_tier1_html(&p_spec));
    }

    let topo_spec = specs::topo_spec(&ctx.state, now_ms);
    let (sh_cnt, ix_cnt) = match &topo_spec {
        graph_ir::VisualSpec::Graph { nodes, .. } => (
            nodes.iter().filter(|n| n.layer == 0 && !n.hidden).count(),
            nodes.iter().filter(|n| n.layer == 1 && !n.hidden).count(),
        ),
        _ => (0, 0),
    };
    let cw = el_by_id(&ctx.doc, "mount-topo")
        .map(|e| e.client_width())
        .unwrap_or(560);
    let topo_sig = format!("{sh_cnt}:{ix_cnt}:{cw}:{}", ctx.is_light());
    if ctx.last_topo_sig != topo_sig {
        ctx.last_topo_sig = topo_sig;
        if let Some((_layout, pkts)) =
            render_graph_svg(&ctx.doc, "mount-topo", &topo_spec, true, ctx.is_light())
        {
            ctx.topo_packets = pkts;
        }
        if let Some(ts) = el_by_id(&ctx.doc, "tstat") {
            ts.set_text_content(Some(&format!(
                "{ix_cnt} indexers (+{}) · {sh_cnt} search heads (+{})",
                ix_cnt.saturating_sub(2),
                sh_cnt.saturating_sub(2),
            )));
        }
    }
    animate_packets(&ctx.topo_packets, t_sec);

    update_ev_stream(ctx, t_sec);
}

fn draw_fleet(ctx: &mut RuntimeCtx, t: f64) {
    let Some(el) = el_by_id(&ctx.doc, "fleet") else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let w = canvas.client_width().max(260) as f64;
    let step = if w < 600.0 { 7.0 } else { 10.0 };
    let cols = (w / step).floor().max(1.0) as usize;
    let rows = FLEET_N.div_ceil(cols);
    let h = rows as f64 * step;
    let dpr = ctx.win.device_pixel_ratio().clamp(1.0, 2.0);
    let tw = (w * dpr) as u32;
    let th = (h * dpr) as u32;
    if canvas.width() != tw || canvas.height() != th {
        canvas.set_width(tw);
        canvas.set_height(th);
        let _ = canvas.style().set_property("height", &format!("{h}px"));
    }
    let Ok(Some(ctx_val)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(c2d) = ctx_val.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };
    let _ = c2d.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    c2d.clear_rect(0.0, 0.0, w, h);

    let big_t = t % 24.0;
    let ex =
        |a: f64, b: f64, t0: f64, t1: f64| a + (b - a) * ((big_t - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let p = if big_t < 0.5 {
        0.0
    } else if big_t < 4.0 {
        0.03
    } else if big_t < 6.0 {
        ex(0.03, 0.16, 4.0, 6.0)
    } else if big_t < 7.0 {
        0.16
    } else if big_t < 11.0 {
        ex(0.16, 0.52, 7.0, 11.0)
    } else if big_t < 12.0 {
        0.52
    } else if big_t < 17.0 {
        ex(0.52, 1.0, 12.0, 17.0)
    } else {
        1.0
    };
    let fade = if big_t > 21.0 {
        (1.0 - (big_t - 21.0) / 3.0).max(0.0)
    } else {
        1.0
    };
    let k = (p * FLEET_N as f64) as usize;
    let pal = palette(ctx.is_light());

    let dot = |i: usize, z: f64| {
        let x = (i % cols) as f64 * step + step * 0.5 - z;
        let y = (i / cols) as f64 * step + step * 0.5 - z;
        c2d.fill_rect(x, y, z * 2.0, z * 2.0);
    };

    c2d.set_global_alpha(0.42 * fade);
    c2d.set_fill_style_str(pal.hair2);
    for i in k..FLEET_N {
        dot(i, 1.6);
    }
    c2d.set_global_alpha(0.9 * fade);
    c2d.set_fill_style_str(pal.accent);
    for i in 0..k {
        dot(i, 1.6);
    }
    c2d.set_global_alpha(fade);
    c2d.set_fill_style_str(pal.text);
    for i in k.saturating_sub(cols * 2)..k {
        if i.is_multiple_of(3) {
            dot(i, 1.9);
        }
    }
    if big_t > 0.5 && big_t < 4.0 {
        c2d.set_fill_style_str(pal.studio);
        c2d.set_global_alpha(0.6 + 0.4 * (t * 9.0).sin());
        for i in 0..36 {
            dot(i, 2.5);
        }
    }
    c2d.set_global_alpha(1.0);

    let phase = if big_t < 0.5 {
        "idle"
    } else if big_t < 4.0 {
        "canary cohort"
    } else if big_t < 7.0 {
        "wave 1"
    } else if big_t < 12.0 {
        "wave 2"
    } else if big_t < 17.0 {
        "wave 3"
    } else {
        "posture verified"
    };
    let shown = (p * 3000.0).round() as usize;
    let status = format!("{phase} · {shown} / 3,000+ hosts");
    if status != ctx.last_fleet_status {
        ctx.last_fleet_status = status.clone();
        if let Some(st) = el_by_id(&ctx.doc, "fstat") {
            st.set_text_content(Some(&status));
        }
    }
}

fn fmt_u32_commas(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().enumerate() {
        let rem = s.len() - i;
        if i > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn update_ev_stream(ctx: &mut RuntimeCtx, t_sec: f64) {
    const TOTAL_EVTS: u32 = 25_234;
    let n = (((t_sec % 12.0) * 3_100.0) as u32).min(TOTAL_EVTS);
    if n < ctx.ev_en {
        ctx.ev_en = 0;
        ctx.ev_lines.clear();
    }
    while ctx.ev_en + 625 <= n || (n == TOTAL_EVTS && ctx.ev_en < TOTAL_EVTS) {
        ctx.ev_en = (ctx.ev_en + 625).min(TOTAL_EVTS);
        let stage = match (ctx.ev_en / 625) % 5 {
            0 => "logstash",
            1 => "kafka   ",
            2 => "splunk  ",
            3 => "watcher ",
            _ => "cert-exp",
        };
        let line = if ctx.ev_en == TOTAL_EVTS || (ctx.ev_en / 625).is_multiple_of(4) {
            format!(
                "evt {:05}  {stage}  <span class='d'>drift -&gt; reconciled</span>",
                ctx.ev_en
            )
        } else {
            format!("evt {:05}  {stage}  cfg == source ok", ctx.ev_en)
        };
        ctx.ev_lines.push(line);
        if ctx.ev_lines.len() > 6 {
            ctx.ev_lines.remove(0);
        }
    }
    if let Some(evn) = el_by_id(&ctx.doc, "evn") {
        evn.set_text_content(Some(&format!("{} / 25,234", fmt_u32_commas(n))));
    }
    if let Some(evb) = el_by_id(&ctx.doc, "evb")
        && let Ok(h) = evb.dyn_into::<web_sys::HtmlElement>()
    {
        let pct = (n as f64 / TOTAL_EVTS as f64) * 100.0;
        let _ = h.style().set_property("width", &format!("{pct:.1}%"));
    }
    if let Some(ev) = el_by_id(&ctx.doc, "ev") {
        ev.set_inner_html(&ctx.ev_lines.join("\n"));
    }
}

fn update_scroll_traj(ctx: &RuntimeCtx) {
    let Some(tj) = el_by_id(&ctx.doc, "traj") else {
        return;
    };
    let ih = ctx
        .win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    let r = tj.get_bounding_client_rect();
    let p = ((ih * 0.65 - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
    if let Ok(he) = tj.dyn_into::<web_sys::HtmlElement>() {
        let _ = he.style().set_property("--p", &format!("{p:.3}"));
        let h_tot = r.height();
        if let Ok(wps) = ctx.doc.query_selector_all(".wp") {
            for i in 0..wps.length() {
                if let Some(n) = wps.item(i)
                    && let Ok(w) = n.dyn_into::<web_sys::HtmlElement>()
                {
                    let on = (w.offset_top() as f64) + 8.0 < p * h_tot;
                    let cls = w.class_list();
                    if on {
                        let _ = cls.add_1("on");
                    } else {
                        let _ = cls.remove_1("on");
                    }
                }
            }
        }
    }
}
