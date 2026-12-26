use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;
use web_ports::BrainReply;
use web_server::{AppState, ServerConfig, build_router, sign_resume_exp};

#[tokio::test]
async fn serves_ssr_pages_with_zstd_and_no_brotli() {
    let app = build_router(AppState::default());

    let res = app
        .clone()
        .oneshot(
            Request::get("/")
                .header(header::ACCEPT_ENCODING, "zstd")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers()
            .get(header::CONTENT_ENCODING)
            .and_then(|v| v.to_str().ok()),
        Some("zstd")
    );
    let compressed = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    let html = String::from_utf8(zstd::decode_all(compressed.as_ref()).unwrap()).unwrap();
    assert!(html.contains("Platform &amp; Observability"));
    assert!(html.contains("/pkg/init.js"));
    assert!(html.contains("kennedy@mosoti.dev:~"));

    let moiric = app
        .clone()
        .oneshot(Request::get("/moiric").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(moiric.status(), StatusCode::OK);
    let m_html = String::from_utf8(
        to_bytes(moiric.into_body(), 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(m_html.contains("HexCore"));
    assert!(m_html.contains("Hephaestus"));

    assert!(html.contains("property=\"og:title\""));

    for path in ["/fonts/inconsolata.woff2", "/fonts/schibsted-grotesk.woff2"] {
        assert!(html.contains(path));
        let font_res = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(font_res.status(), StatusCode::OK);
        assert_eq!(
            font_res
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("font/woff2")
        );
    }
}

#[tokio::test]
async fn sends_the_theme_the_visitor_chose_and_dark_otherwise() {
    let app = build_router(AppState::default());
    let cases = [
        (None, "dark"),
        (Some("theme=light"), "light"),
        (Some("other=1; theme=light"), "light"),
        (Some("theme=dark"), "dark"),
        (Some("theme=\"><script>"), "dark"),
    ];
    for path in ["/", "/moiric", "/no-such-page"] {
        for (cookie, theme) in cases {
            let mut req = Request::get(path);
            if let Some(cookie) = cookie {
                req = req.header(header::COOKIE, cookie);
            }
            let res = app
                .clone()
                .oneshot(req.body(Body::empty()).unwrap())
                .await
                .unwrap();
            let varies = res
                .headers()
                .get_all(header::VARY)
                .iter()
                .any(|v| v == "Cookie");
            assert!(varies, "{path} must not share a cache entry between themes");
            let body = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
            let html = String::from_utf8_lossy(&body);
            let root = format!("<html lang=\"en\" data-theme=\"{theme}\">");
            assert!(html.contains(&root), "{path} with {cookie:?}");
        }
    }
}

#[tokio::test]
async fn unknown_pages_get_a_friendly_404() {
    let res = build_router(AppState::default())
        .oneshot(Request::get("/no-such-page").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let body = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&body).contains("drifted off"));
}

#[tokio::test]
async fn serves_spec_grounded_ask_and_rejects_bad_pkg() {
    let app = build_router(AppState::default());

    let bad_pkg = app
        .clone()
        .oneshot(
            Request::get("/pkg/../../etc/passwd")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_pkg.status(), StatusCode::NOT_FOUND);

    let spec_res = app
        .clone()
        .oneshot(
            Request::get("/api/spec/hexcore")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(spec_res.status(), StatusCode::OK);
    let spec_body: serde_json::Value =
        serde_json::from_slice(&to_bytes(spec_res.into_body(), 64 * 1024).await.unwrap()).unwrap();
    assert_eq!(spec_body["valid"], true);

    let ask_res = app
        .oneshot(
            Request::post("/api/ask")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"question":"Explain Nomos"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ask_res.status(), StatusCode::OK);
    let body = to_bytes(ask_res.into_body(), 64 * 1024).await.unwrap();
    let reply: BrainReply = serde_json::from_slice(&body).unwrap();
    assert_eq!(reply.citations.len(), 1);
    assert_eq!(reply.citations[0].id, "repo:nomos");
}

#[tokio::test]
async fn enforces_ask_limits_and_behind_proxy_headers() {
    let cfg = ServerConfig {
        behind_proxy: true,
        ..ServerConfig::default()
    };
    let app = build_router(AppState::from_config(cfg));

    let root = app
        .clone()
        .oneshot(
            Request::get("/")
                .header(header::ACCEPT_ENCODING, "zstd")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(root.status(), StatusCode::OK);
    assert!(root.headers().get(header::CONTENT_ENCODING).is_none());
    assert!(
        root.headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .is_none()
    );

    let long_q = "a".repeat(513);
    let q_res = app
        .clone()
        .oneshot(
            Request::post("/api/ask")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(r#"{{"question":"{long_q}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(q_res.status(), StatusCode::BAD_REQUEST);

    let big_body = "x".repeat(5 * 1024);
    let big_res = app
        .oneshot(
            Request::post("/api/ask")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(r#"{{"question":"{big_body}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(big_res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn verifies_hmac_signed_resume_downloads() {
    let tmp_pdf =
        std::env::temp_dir().join(format!("mosoti-test-resume-{}.pdf", std::process::id()));
    std::fs::write(&tmp_pdf, b"%PDF-1.4 dummy").unwrap();
    let key = b"test-hmac-secret-key-bytes-0123456789".to_vec();
    let cfg = ServerConfig {
        resume_key: Some(key.clone()),
        resume_pdf_path: Some(tmp_pdf.clone()),
        ..ServerConfig::default()
    };
    let app = build_router(AppState::from_config(cfg));

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let exp = now + 3600;
    let sig = sign_resume_exp(&key, exp);

    let ok = app
        .clone()
        .oneshot(
            Request::get(format!("/resume?exp={exp}&sig={sig}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    assert_eq!(
        ok.headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        ok.headers()
            .get("x-robots-tag")
            .and_then(|v| v.to_str().ok()),
        Some("noindex, nofollow, noarchive")
    );

    let bad_sig = app
        .clone()
        .oneshot(
            Request::get(format!("/resume?exp={exp}&sig={}", "0".repeat(64)))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_sig.status(), StatusCode::NOT_FOUND);

    let old_exp = now.saturating_sub(10);
    let old_sig = sign_resume_exp(&key, old_exp);
    let expired = app
        .oneshot(
            Request::get(format!("/resume?exp={old_exp}&sig={old_sig}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(expired.status(), StatusCode::NOT_FOUND);

    let _ = std::fs::remove_file(&tmp_pdf);
}

#[tokio::test]
async fn ingests_valid_traces_propagates_header_and_redacts_resume_sig() {
    use tokio::io::AsyncReadExt;
    use tokio::net::UnixListener;
    use tokio::time::{Duration, timeout};

    let base = if std::path::Path::new("/data/tmp").is_dir() {
        std::path::PathBuf::from("/data/tmp")
    } else {
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        home.join(".mosoti-web-ci-tmp")
    };
    let dir = base.join(format!(
        "mosoti-http-trace-test-{}-{}",
        std::process::id(),
        web_server::telemetry::now_ns()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let sock_path = dir.join("spindle.sock");
    let listener = UnixListener::bind(&sock_path).unwrap();

    let collector = tokio::spawn(async move {
        use tokio::io::AsyncWriteExt;
        let mut frames = Vec::new();
        for _ in 0..5 {
            let Ok(Ok((mut stream, _))) =
                timeout(Duration::from_millis(600), listener.accept()).await
            else {
                break;
            };
            let mut len_buf = [0u8; 4];
            if stream.read_exact(&mut len_buf).await.is_err() {
                continue;
            }
            let body_len = u32::from_be_bytes(len_buf) as usize;
            let mut body = vec![0u8; body_len];
            if stream.read_exact(&mut body).await.is_err() {
                continue;
            }
            frames.push(String::from_utf8_lossy(&body).into_owned());
            let reply = br#"{"result":"receipt","receipt":{"id":1}}"#;
            let rlen = (reply.len() as u32).to_be_bytes();
            let _ = stream.write_all(&rlen).await;
            let _ = stream.write_all(reply).await;
            let _ = stream.flush().await;
        }
        frames
    });

    let tmp_pdf = dir.join("resume.pdf");
    std::fs::write(&tmp_pdf, b"%PDF-1.4 dummy").unwrap();
    let key = b"test-hmac-secret-key-bytes-0123456789".to_vec();
    let cfg = ServerConfig {
        resume_key: Some(key.clone()),
        resume_pdf_path: Some(tmp_pdf.clone()),
        spindle_socket: Some(sock_path.clone()),
        host_resource: String::from("host/test"),
        ..ServerConfig::default()
    };
    let app = build_router(AppState::from_config(cfg));

    // Valid user trace returns 204 and echoes X-Trace-Id
    let ok_trace = app
        .clone()
        .oneshot(
            Request::post("/api/trace")
                .header(header::CONTENT_TYPE, "application/json")
                .header("x-trace-id", "deadbeef01234567")
                .body(Body::from(
                    r#"{"trace_id":"deadbeef01234567","site":"kennedy","event":{"kind":"terminal_cmd","verb":"help"}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_trace.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        ok_trace
            .headers()
            .get("x-trace-id")
            .and_then(|v| v.to_str().ok()),
        Some("deadbeef01234567")
    );

    // Invalid trace_id returns 400
    let bad_trace = app
        .clone()
        .oneshot(
            Request::post("/api/trace")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"trace_id":"bad","site":"kennedy","event":{"kind":"terminal_cmd","verb":"help"}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_trace.status(), StatusCode::BAD_REQUEST);

    // Resume call with secret sig must never leak sig or exp in emitted telemetry
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let exp = now + 3600;
    let sig = sign_resume_exp(&key, exp);
    let resume_res = app
        .oneshot(
            Request::get(format!("/resume?exp={exp}&sig={sig}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resume_res.status(), StatusCode::OK);

    let frames = collector.await.unwrap();
    assert!(!frames.is_empty(), "expected Spindle frames");
    let joined = frames.join("\n");
    assert!(joined.contains("mosoti-web-ui"), "{joined}");
    assert!(joined.contains("ui.terminal_cmd"), "{joined}");
    assert!(joined.contains("mosoti.resume"), "{joined}");
    assert!(joined.contains("outcome=ok"), "{joined}");
    assert!(!joined.contains(&sig), "HMAC sig leaked in telemetry!");

    let _ = std::fs::remove_dir_all(&dir);
}
