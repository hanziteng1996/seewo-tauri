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
    log_msg("=== Seewo Tauri started (devtools build) ===");
    tauri::Builder::default()
        .plugin(tauri_plugin_devtools::init())
        .on_page_load(|_window, payload| {
            let url = payload.url();
            let ev = format!("{:?}", payload.event());
            log_msg(&format!("[PAGE] {} {}", ev, url));
        })
        .setup(|_app| {
            // 自动打开 DevTools，方便主人按 F12 看 Console
            if let Some(window) = _app.get_webview_window("main") {
                window.open_devtools();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}