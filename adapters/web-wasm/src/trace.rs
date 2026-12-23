#![forbid(unsafe_code)]

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_ports::{ThemeMode, TraceKind, TraceSite, UserTraceEvent, ViewportClass};
use web_sys::{Headers, Request, RequestInit, RequestMode, Window};

pub fn new_trace_id() -> String {
    let hi = (js_sys::Math::random() * 4_294_967_296.0) as u32;
    let lo = (js_sys::Math::random() * 4_294_967_296.0) as u32;
    format!("{hi:08x}{lo:08x}")
}

pub fn viewport_class(win: &Window) -> ViewportClass {
    let w = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    if w < 640.0 {
        ViewportClass::Mobile
    } else if w < 1024.0 {
        ViewportClass::Tablet
    } else {
        ViewportClass::Desktop
    }
}

pub fn theme_mode(is_light: bool) -> ThemeMode {
    if is_light {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

pub fn trace_site(is_moiric: bool) -> TraceSite {
    if is_moiric {
        TraceSite::Moiric
    } else {
        TraceSite::Kennedy
    }
}

pub fn emit(win: &Window, trace_id: &str, site: TraceSite, event: TraceKind) {
    let payload = UserTraceEvent {
        trace_id: trace_id.to_owned(),
        site,
        event,
    };
    if payload.validate().is_err() {
        return;
    }
    let Ok(body) = serde_json::to_string(&payload) else {
        return;
    };
    let win = win.clone();
    let tid = trace_id.to_owned();
    spawn_local(async move {
        let init = RequestInit::new();
        init.set_method("POST");
        init.set_mode(RequestMode::SameOrigin);
        init.set_body(&JsValue::from_str(&body));
        let Ok(headers) = Headers::new() else {
            return;
        };
        let _ = headers.set("Content-Type", "application/json");
        let _ = headers.set("X-Trace-Id", &tid);
        init.set_headers(&headers);
        let Ok(req) = Request::new_with_str_and_init("/api/trace", &init) else {
            return;
        };
        let _ = JsFuture::from(win.fetch_with_request(&req)).await;
    });
}
