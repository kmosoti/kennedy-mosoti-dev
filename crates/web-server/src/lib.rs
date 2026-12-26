#![forbid(unsafe_code)]

pub mod telemetry;

use axum::extract::{Extension, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use brain_fake::FakeBrain;
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::json;
use sha2::Sha256;
use sim_kernel::{MoiricRepo, SimState, SiteView, specs};
use std::collections::BTreeMap;
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use telemetry::SpindleSink;
use tower::limit::ConcurrencyLimitLayer;
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use web_ports::{BrainRequest, CharacterBrain, UserTraceEvent, is_valid_trace_id};
use web_ui::{StaticPaths, Theme};

type HmacSha256 = Hmac<Sha256>;
type PkgAssetMap = BTreeMap<String, (&'static str, Arc<[u8]>)>;

const INCONSOLATA_WOFF2: &[u8] = include_bytes!("../assets/inconsolata.woff2");
const SCHIBSTED_GROTESK_WOFF2: &[u8] = include_bytes!("../assets/schibsted-grotesk.woff2");
const MAX_ASK_BODY_BYTES: usize = 4 * 1024;
const MAX_TRACE_BODY_BYTES: usize = 2 * 1024;
const MAX_QUESTION_BYTES: usize = 512;
const MAX_INFLIGHT_REQUESTS: usize = 64;
const REQUEST_TIMEOUT_SECS: u64 = 5;
const TRACE_HEADER: HeaderName = HeaderName::from_static("x-trace-id");

static TRACE_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
struct RequestTraceId(String);

fn mint_trace_id() -> String {
    let seq = TRACE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let ns = telemetry::now_ns();
    let mixed = ns ^ seq.rotate_left(17) ^ 0x9e37_79b9_7f4a_7c15;
    format!("{mixed:016x}")
}

fn normalize_op(method: &str, path: &str) -> &'static str {
    match (method, path) {
        ("GET", "/") => "GET /",
        ("GET", "/moiric") => "GET /moiric",
        ("GET", "/healthz") => "GET /healthz",
        ("POST", "/api/ask") => "POST /api/ask",
        ("POST", "/api/trace") => "POST /api/trace",
        ("GET", p) if p.starts_with("/api/spec/") => "GET /api/spec",
        ("GET", "/resume") => "GET /resume",
        ("GET", p) if p.starts_with("/pkg/") => "GET /pkg",
        ("GET", p) if p.starts_with("/fonts/") => "GET /fonts",
        _ => "OTHER",
    }
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub pkg_dir: PathBuf,
    pub static_paths: StaticPaths,
    pub behind_proxy: bool,
    pub resume_key: Option<Vec<u8>>,
    pub resume_pdf_path: Option<PathBuf>,
    pub spindle_socket: Option<PathBuf>,
    pub host_resource: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        let default_pkg = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist/pkg");
        Self {
            pkg_dir: default_pkg,
            static_paths: StaticPaths::default(),
            behind_proxy: false,
            resume_key: None,
            resume_pdf_path: None,
            spindle_socket: None,
            host_resource: String::from("host/local"),
        }
    }
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let default_pkg = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist/pkg");
        let pkg_dir = std::env::var("MOSOTI_WEB_PKG_DIR")
            .map(PathBuf::from)
            .unwrap_or(default_pkg);
        let static_paths = std::env::var("MOSOTI_WEB_STATIC_MANIFEST")
            .ok()
            .and_then(|p| load_static_manifest(FsPath::new(&p)))
            .unwrap_or_default();
        let behind_proxy = std::env::var("MOSOTI_WEB_BEHIND_PROXY")
            .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let resume_key_path = std::env::var("MOSOTI_WEB_RESUME_KEY_FILE")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("CREDENTIALS_DIRECTORY")
                    .ok()
                    .map(|dir| PathBuf::from(dir).join("resume-hmac.key"))
            });
        let resume_key = resume_key_path
            .and_then(|p| std::fs::read(p).ok())
            .filter(|b| !b.is_empty())
            .map(|mut b| {
                while matches!(b.last(), Some(b'\n' | b'\r')) {
                    b.pop();
                }
                b
            });
        let resume_pdf_path = std::env::var("MOSOTI_WEB_RESUME_PDF_FILE")
            .ok()
            .map(PathBuf::from);
        let spindle_socket = std::env::var("SPINDLE_SOCKET")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        let host_resource = std::env::var("MOSOTI_WEB_HOST_RESOURCE")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| String::from("host/local"));
        Self {
            pkg_dir,
            static_paths,
            behind_proxy,
            resume_key,
            resume_pdf_path,
            spindle_socket,
            host_resource,
        }
    }
}

fn load_static_manifest(path: &FsPath) -> Option<StaticPaths> {
    let raw = std::fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let init_js = val.get("init_js")?.as_str()?.to_owned();
    let font_woff2 = val.get("font_woff2")?.as_str()?.to_owned();
    let font_sans_woff2 = val.get("font_sans_woff2")?.as_str()?.to_owned();
    Some(StaticPaths {
        init_js,
        font_woff2,
        font_sans_woff2,
    })
}

/// A page rendered once for each theme. The right one goes out first time, so
/// nothing has to be recolored after it loads.
#[derive(Clone)]
struct Page {
    dark: Arc<str>,
    light: Arc<str>,
}

impl Page {
    fn new(render: impl Fn(Theme) -> String) -> Self {
        Self {
            dark: render(Theme::Dark).into(),
            light: render(Theme::Light).into(),
        }
    }

    fn reply(&self, status: StatusCode, headers: &HeaderMap) -> Response {
        let html = match chosen_theme(headers) {
            Theme::Dark => &self.dark,
            Theme::Light => &self.light,
        };
        let vary = [(header::VARY, "Cookie")];
        (status, vary, Html(html.to_string())).into_response()
    }
}

/// The theme switch keeps the visitor's choice in a cookie.
fn chosen_theme(headers: &HeaderMap) -> Theme {
    let light = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .any(|pair| pair.trim() == "theme=light");
    if light { Theme::Light } else { Theme::Dark }
}

#[derive(Clone)]
pub struct AppState {
    brain: Arc<dyn CharacterBrain>,
    kennedy: Page,
    moiric: Page,
    not_found: Page,
    pkg_assets: Arc<PkgAssetMap>,
    behind_proxy: bool,
    resume_key: Option<Arc<[u8]>>,
    resume_pdf_path: Option<PathBuf>,
    telemetry: Option<Arc<SpindleSink>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::from_config(ServerConfig::default())
    }
}

impl AppState {
    pub fn from_env() -> Self {
        Self::from_config(ServerConfig::from_env())
    }

    pub fn from_config(cfg: ServerConfig) -> Self {
        let paths = &cfg.static_paths;
        let page = |site| Page::new(|theme| web_ui::render_page_with_paths(site, paths, theme));
        let kennedy = page(SiteView::Kennedy);
        let moiric = page(SiteView::Moiric);
        let not_found = Page::new(|theme| web_ui::render_not_found(paths, theme));

        let mut pkg_assets = BTreeMap::new();
        for (name, mime) in [
            ("init.js", "application/javascript; charset=utf-8"),
            ("web_wasm.js", "application/javascript; charset=utf-8"),
            ("web_wasm_bg.wasm", "application/wasm"),
        ] {
            let path = cfg.pkg_dir.join(name);
            if let Ok(bytes) = std::fs::read(&path) {
                pkg_assets.insert(name.to_owned(), (mime, Arc::from(bytes)));
            }
        }

        let telemetry = cfg
            .spindle_socket
            .map(|sock| SpindleSink::new(sock, "mosoti-web", cfg.host_resource));

        Self {
            brain: Arc::new(FakeBrain),
            kennedy,
            moiric,
            not_found,
            pkg_assets: Arc::new(pkg_assets),
            behind_proxy: cfg.behind_proxy,
            resume_key: cfg.resume_key.map(Arc::from),
            resume_pdf_path: cfg.resume_pdf_path,
            telemetry,
        }
    }
}

pub fn build_router(state: AppState) -> Router {
    let behind_proxy = state.behind_proxy;
    let ask_route = post(ask).layer(RequestBodyLimitLayer::new(MAX_ASK_BODY_BYTES));
    let trace_route = post(ingest_trace).layer(RequestBodyLimitLayer::new(MAX_TRACE_BODY_BYTES));
    let mut router = Router::new()
        .route("/", get(kennedy_page))
        .route("/moiric", get(moiric_page))
        .route("/healthz", get(healthz))
        .route(
            "/fonts/inconsolata.woff2",
            get(|| async { font(INCONSOLATA_WOFF2) }),
        )
        .route(
            "/fonts/schibsted-grotesk.woff2",
            get(|| async { font(SCHIBSTED_GROTESK_WOFF2) }),
        )
        .fallback(not_found)
        .route("/pkg/{file}", get(pkg_asset))
        .route("/api/spec/{repo}", get(repo_spec_json))
        .route("/api/ask", ask_route)
        .route("/api/trace", trace_route)
        .route("/resume", get(resume_download))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            trace_request_middleware,
        ))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(16 * 1024))
        .layer(ConcurrencyLimitLayer::new(MAX_INFLIGHT_REQUESTS))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(REQUEST_TIMEOUT_SECS),
        ));

    if !behind_proxy {
        let csp = "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'wasm-unsafe-eval'; img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'none'; object-src 'none'";
        router = router
            .layer(SetResponseHeaderLayer::overriding(
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(csp),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::REFERRER_POLICY,
                HeaderValue::from_static("strict-origin-when-cross-origin"),
            ))
            .layer(CompressionLayer::new().zstd(true).gzip(true));
    }

    router
}

async fn kennedy_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    state.kennedy.reply(StatusCode::OK, &headers)
}

async fn moiric_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    state.moiric.reply(StatusCode::OK, &headers)
}

async fn not_found(State(state): State<AppState>, headers: HeaderMap) -> Response {
    state.not_found.reply(StatusCode::NOT_FOUND, &headers)
}

async fn healthz() -> StatusCode {
    StatusCode::OK
}

fn font(bytes: &'static [u8]) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
        .into_response()
}

async fn pkg_asset(State(state): State<AppState>, Path(file): Path<String>) -> Response {
    let Some((mime, bytes)) = state.pkg_assets.get(&file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, *mime),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        bytes.as_ref().to_vec(),
    )
        .into_response()
}

async fn repo_spec_json(Path(slug): Path<String>) -> Response {
    let Some(repo) = MoiricRepo::ALL.into_iter().find(|r| r.slug() == slug) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "unknown repo" })),
        )
            .into_response();
    };
    let st = SimState {
        repo,
        ..SimState::default()
    };
    let spec = specs::repo_spec(&st);
    let validation = graph_ir::validate(&spec);
    Json(json!({
        "repo": repo.name(),
        "valid": validation.is_ok(),
        "errors": validation.err().map(|e| format!("{e:?}")),
        "spec": spec,
    }))
    .into_response()
}

async fn trace_request_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let incoming = req
        .headers()
        .get(&TRACE_HEADER)
        .and_then(|v| v.to_str().ok())
        .filter(|s| is_valid_trace_id(s))
        .map(str::to_owned);
    let trace_id = incoming.unwrap_or_else(mint_trace_id);
    let op = normalize_op(req.method().as_str(), req.uri().path());
    req.extensions_mut()
        .insert(RequestTraceId(trace_id.clone()));

    let mut resp = next.run(req).await;
    if let Ok(hdr_val) = HeaderValue::from_str(&trace_id) {
        resp.headers_mut().insert(TRACE_HEADER, hdr_val);
    }

    let status = resp.status();
    if let Some(sink) = &state.telemetry
        && (op != "GET /healthz" || status.as_u16() >= 400)
    {
        let dur_ns = started.elapsed().as_nanos().min(u64::MAX as u128) as u64;
        sink.service_request(
            "mosoti-web",
            op,
            dur_ns,
            status.as_u16() < 500,
            Some(trace_id),
        );
    }
    resp
}

async fn ask(
    State(state): State<AppState>,
    Extension(trace): Extension<RequestTraceId>,
    Json(req): Json<BrainRequest>,
) -> Response {
    if req.question.len() > MAX_QUESTION_BYTES {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "question exceeds 512 bytes" })),
        )
            .into_response();
    }
    let reply = state.brain.respond(&req);
    if let Some(sink) = &state.telemetry {
        let msg = json!({
            "q_len": req.question.len(),
            "evidence": reply.evidence,
            "citations": reply.citations.len(),
            "trace_id": trace.0,
        })
        .to_string();
        sink.event("mosoti.ask", msg);
    }
    Json(reply).into_response()
}

async fn ingest_trace(State(state): State<AppState>, Json(ev): Json<UserTraceEvent>) -> Response {
    if ev.validate().is_err() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if let Some(sink) = &state.telemetry {
        sink.service_request(
            "mosoti-web-ui",
            ev.event.operation_name(),
            0,
            true,
            Some(ev.trace_id.clone()),
        );
        let msg = json!({
            "site": ev.site,
            "event": ev.event,
            "trace_id": ev.trace_id,
        })
        .to_string();
        sink.event("mosoti.ui", msg);
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
struct ResumeQuery {
    exp: Option<u64>,
    sig: Option<String>,
}

pub fn verify_resume_sig(key: &[u8], exp: u64, sig_hex: &str, now_secs: u64) -> bool {
    if now_secs > exp || sig_hex.len() != 64 {
        return false;
    }
    let Some(sig_bytes) = decode_hex_32(sig_hex) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(key) else {
        return false;
    };
    mac.update(format!("resume:v1:{exp}").as_bytes());
    mac.verify_slice(&sig_bytes).is_ok()
}

pub fn sign_resume_exp(key: &[u8], exp: u64) -> String {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(format!("resume:v1:{exp}").as_bytes());
    let tag = mac.finalize().into_bytes();
    let mut out = String::with_capacity(64);
    for b in tag {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn decode_hex_32(s: &str) -> Option<[u8; 32]> {
    let bytes = s.as_bytes();
    if bytes.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    Some(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn record_resume_outcome(state: &AppState, outcome: &str) {
    if let Some(sink) = &state.telemetry {
        sink.event("mosoti.resume", format!("outcome={outcome}"));
    }
}

async fn resume_download(State(state): State<AppState>, Query(q): Query<ResumeQuery>) -> Response {
    let (Some(key), Some(pdf_path), Some(exp), Some(sig)) = (
        state.resume_key.as_deref(),
        state.resume_pdf_path.as_deref(),
        q.exp,
        q.sig.as_deref(),
    ) else {
        record_resume_outcome(&state, "missing_params");
        return StatusCode::NOT_FOUND.into_response();
    };
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(u64::MAX);
    if !verify_resume_sig(key, exp, sig, now_secs) {
        record_resume_outcome(&state, "invalid_or_expired");
        return StatusCode::NOT_FOUND.into_response();
    }
    match tokio::fs::read(pdf_path).await {
        Ok(bytes) => {
            record_resume_outcome(&state, "ok");
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/pdf"),
                    (
                        header::CONTENT_DISPOSITION,
                        "attachment; filename=\"Kennedy-Mosoti-Resume.pdf\"",
                    ),
                    (header::CACHE_CONTROL, "private, no-store"),
                    (
                        header::HeaderName::from_static("x-robots-tag"),
                        "noindex, nofollow, noarchive",
                    ),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => {
            record_resume_outcome(&state, "io_error");
            StatusCode::NOT_FOUND.into_response()
        }
    }
}
