#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use web_server::{AppState, build_router};

#[tokio::main]
async fn main() {
    let app = build_router(AppState::from_env());

    if let Ok(sock_path) = env::var("MOSOTI_WEB_UNIX_SOCKET") {
        let p = Path::new(&sock_path);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let listener = tokio::net::UnixListener::bind(p).expect("bind Unix socket listener");
        fs::set_permissions(p, fs::Permissions::from_mode(0o660)).expect("chmod Unix socket 0660");
        println!("mosoti-web listening on unix://{sock_path}");
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .expect("serve HTTP over Unix socket");
        let _ = fs::remove_file(p);
        return;
    }

    let bind = env::var("MOSOTI_WEB_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8080"));
    let addr: SocketAddr = bind.parse().expect("valid MOSOTI_WEB_BIND socket address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind TCP listener");
    println!("mosoti-web listening on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("serve HTTP");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install SIGINT handler");
    };
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
