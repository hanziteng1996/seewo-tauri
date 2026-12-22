#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::fs::OpenOptions;
use std::io::Write;

fn log_msg(msg: &str) {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    let log_path = exe_dir.join("seewo-debug.log");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

// 插件钩子：记录每次导航 URL（含 query + hash），放行所有
fn nav_logger_plugin() -> tauri::plugin::TauriPlugin {
    tauri::plugin::Builder::new("seewo-nav-logger")
        .on_navigation(|_window, url| {
            log_msg(&format!("[NAV] -> {}", url));
            true
        })
        .build()
}

fn main() {
    log_msg("=== Seewo Tauri started (nav-log build v2) ===");
    tauri::Builder::default()
        .plugin(nav_logger_plugin())
        .on_page_load(|_window, payload| {
            let url = payload.url();
            let ev = format!("{:?}", payload.event());
            log_msg(&format!("[PAGE] {} {}", ev, url));
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}