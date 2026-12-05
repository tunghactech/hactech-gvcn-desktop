#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod analytics;
mod db;
mod excel;
mod models;
mod qlgg;
mod server;

use anyhow::Result;
use std::net::SocketAddr;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::Notify;

use crate::db::Database;
use crate::server::{build_router, AppState};

fn launch_desktop_window(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::path::Path;
        let edge_candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        ];
        for bin in edge_candidates {
            if Path::new(bin).exists() {
                let app_arg = format!("--app={}", url);
                if Command::new(bin)
                    .args([&app_arg, "--window-size=1380,880"])
                    .spawn()
                    .is_ok()
                {
                    return;
                }
            }
        }
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }

    #[cfg(target_os = "linux")]
    {
        if std::env::var("NO_BROWSER").is_err() {
            let _ = Command::new("xdg-open").arg(url).spawn();
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let db = Arc::new(Database::open_default()?);
    tracing::info!("CSDL SQLite cục bộ: {:?}", db.db_path);

    let shutdown_notify = Arc::new(Notify::new());
    let state = Arc::new(AppState {
        db,
        session_password: Mutex::new(String::new()),
        shutdown_notify: shutdown_notify.clone(),
    });

    let app = build_router(state);

    // Ưu tiên cổng 18088, nếu bận sẽ tự chọn cổng trống
    let listener = match TcpListener::bind("127.0.0.1:18088").await {
        Ok(l) => l,
        Err(_) => TcpListener::bind("127.0.0.1:0").await?,
    };
    let addr: SocketAddr = listener.local_addr()?;
    let url = format!("http://127.0.0.1:{}", addr.port());
    tracing::info!("HACTECH GVCN Desktop đang chạy tại {}", url);

    let url_clone = url.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
        launch_desktop_window(&url_clone);
    });

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = shutdown_notify.notified() => {
                    tracing::info!("Nhận lệnh thoát ứng dụng từ giao diện.");
                }
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("Nhận tín hiệu Ctrl+C, đang dừng ứng dụng...");
                }
            }
        })
        .await?;

    Ok(())
}
