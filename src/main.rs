#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod analytics;
mod db;
mod excel;
mod models;
mod parent_scripts;
mod qlgg;
mod report_template;
mod ui;
mod updater;

use std::sync::Arc;

use crate::db::Database;
use crate::ui::GvcnApp;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let db = Arc::new(Database::open_default().expect("Không thể mở CSDL SQLite cục bộ"));
    tracing::info!("CSDL SQLite cục bộ: {:?}", db.db_path);

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HACTECH GVCN Desktop v3.0 — Quản lý Giáo viên Chủ nhiệm")
            .with_inner_size([1380.0, 860.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "HACTECH GVCN Desktop",
        native_options,
        Box::new(move |cc| Ok(Box::new(GvcnApp::new(cc, db)))),
    )
}
