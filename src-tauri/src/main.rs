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

fn main() {
    log_msg("=== Seewo Tauri started (nav-log build) ===");
    tauri::Builder::default()
        .on_navigation(|url| {
            // 记录每次即将发生的导航（含完整 URL + 参数 + hash）
            log_msg(&format!("[NAV] -> {}", url));
            // 放行所有 seewo 域 + 本地 IPC，其余也放行（诊断期不拦）
            true
        })
        .on_page_load(|_window, payload| {
            let url = payload.url();
            let ev = format!("{:?}", payload.event());
            log_msg(&format!("[PAGE] {} {}", ev, url));
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}