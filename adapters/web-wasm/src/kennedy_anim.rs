use crate::dom_render::render_tier1_html;
use crate::{RuntimeCtx, el_by_id, on_click};
use sim_kernel::rollout::{FLEET, RolloutFrame, RolloutMode, ServerState, rollout_frame};
use sim_kernel::{CoreInput, specs};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    on_click(ctx, "btn-drain", |c| {
        c.dispatch(CoreInput::ToggleDrain);
        if let Some(b) = el_by_id(&c.doc, "btn-drain") {
            b.set_text_content(Some(if c.state.drain {
                "Stop reading the messages"
            } else {
                "Start reading the messages"
            }));
        }
    });
    on_click(ctx, "btn-staged", |c| restart(c, RolloutMode::Staged));
    on_click(ctx, "btn-at-once", |c| restart(c, RolloutMode::AllAtOnce));
}

fn restart(ctx: &mut RuntimeCtx, mode: RolloutMode) {
    ctx.rollout_mode = mode;
    ctx.rollout_start_ms = Some(ctx.last_ts_ms);
}

pub fn frame(ctx: &mut RuntimeCtx, ts_ms: f64) {
    draw_rollout(ctx, ts_ms);

    let spec = specs::pipe_spec(&ctx.state);
    let html = render_tier1_html(&spec);
    if html != ctx.last_pipe_html {
        if let Some(mount) = el_by_id(&ctx.doc, "mount-pipe") {
            mount.set_inner_html(&html);
        }
        ctx.last_pipe_html = html;
    }
}

fn draw_rollout(ctx: &mut RuntimeCtx, ts_ms: f64) {
    let Some(canvas) =
        el_by_id(&ctx.doc, "fleet").and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };

    // Hold the first run until the reader can see it.
    if ctx.rollout_start_ms.is_none() {
        let view_h = ctx
            .win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);
        if canvas.get_bounding_client_rect().top() < view_h * 0.7 {
            ctx.rollout_start_ms = Some(ts_ms);
        }
    }
    let elapsed = match ctx.rollout_start_ms {
        Some(_) if ctx.reduced_motion => u64::MAX,
        Some(start) => (ts_ms - start).max(0.0) as u64,
        None => 0,
    };
    let f = rollout_frame(ctx.rollout_mode, elapsed);

    let w = f64::from(canvas.client_width().max(260));
    let sig = format!("{:?}:{}:{w}:{}", f.state, f.count, ctx.is_light());
    if sig != ctx.last_rollout_sig {
        paint(ctx, &canvas, w, f);
        ctx.last_rollout_sig = sig;
    }
    if f.message != ctx.last_rollout_message {
        if let Some(el) = el_by_id(&ctx.doc, "fstat") {
            el.set_text_content(Some(f.message));
        }
        if let Some(demo) = el_by_id(&ctx.doc, "rollout") {
            let state = if f.state == ServerState::Broken {
                "broken"
            } else {
                "ok"
            };
            let _ = demo.set_attribute("data-state", state);
        }
        ctx.last_rollout_message = f.message;
    }
}

fn paint(ctx: &RuntimeCtx, canvas: &HtmlCanvasElement, w: f64, f: RolloutFrame) {
    let target_step = if w < 600.0 { 6.0 } else { 10.0 };
    let cols = (w / target_step).floor().max(1.0) as u32;
    let step = w / f64::from(cols);
    let h = f64::from(FLEET.div_ceil(cols)) * step;
    let dpr = ctx.win.device_pixel_ratio().clamp(1.0, 2.0);
    canvas.set_width((w * dpr) as u32);
    canvas.set_height((h * dpr) as u32);
    let _ = canvas.style().set_property("height", &format!("{h}px"));

    let Some(c2d) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|v| v.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    let _ = c2d.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

    // Canvas cannot read CSS variables, so these mirror css.rs.
    let light = ctx.is_light();
    let waiting = if light { "#d3d6da" } else { "#3b3e43" };
    let reached = match (f.state, light) {
        (ServerState::Updating, true) => "#1f5fcc",
        (ServerState::Updating, false) => "#86b0ff",
        (ServerState::Broken, true) => "#c42b2b",
        (ServerState::Broken, false) => "#ff8078",
        (ServerState::Healthy, true) => "#197a48",
        (ServerState::Healthy, false) => "#57c98e",
    };
    let size = step * 0.76;
    for i in 0..FLEET {
        if i == 0 || i == f.count {
            c2d.set_fill_style_str(if i < f.count { reached } else { waiting });
        }
        c2d.fill_rect(
            f64::from(i % cols) * step,
            f64::from(i / cols) * step,
            size,
            size,
        );
    }
}
