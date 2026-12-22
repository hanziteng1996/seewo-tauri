#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

fn log_msg(msg: &str) {
    // 日志写到 exe 同目录，方便主人直接找
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    let log_path = exe_dir.join("seewo-debug.log");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = writeln!(f, "[{}] {}", {
            use std::time::{SystemTime, UNIX_EPOCH};
            SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
        }, msg);
    }
}

fn main() {
    log_msg("=== Seewo Tauri started ===");
    tauri::Builder::default()
        .on_page_load(|_webview, payload| {
            let url = payload.url();
            let event = match payload.navigation_type() {
                tauri::PageLoadEvent::Started => "Started",
                tauri::PageLoadEvent::Finished => "Finished",
            };
            log_msg(&format!("[PAGE] {} {}", event, url));
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}