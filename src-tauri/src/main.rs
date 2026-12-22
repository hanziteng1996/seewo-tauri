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
    log_msg("=== Seewo Tauri started (js-hook build) ===");
    tauri::Builder::default()
        .on_page_load(|window, payload| {
            let url = payload.url();
            let ev = format!("{:?}", payload.event());
            log_msg(&format!("[PAGE] {} {}", ev, url));
            // 注入 JS 错误钩子：捕获 window.onerror + unhandledrejection，
            // 通过 Tauri IPC（withGlobalTauri 已注入 __TAURI__）回传 Rust 端写日志
            let _ = window.eval(
                r#"
                (function(){
                  if (window.__seewoErrHook) return;
                  window.__seewoErrHook = true;
                  function send(msg){
                    try {
                      if (window.__TAURI__ && window.__TAURI__.event) {
                        window.__TAURI__.event.emit('seewo-js-error', msg);
                      }
                    } catch(e){}
                  }
                  window.addEventListener('error', function(e){
                    var src = e.message || '';
                    if (e.filename) src += ' @ ' + e.filename + ':' + e.lineno;
                    send('JS-ERROR: ' + src);
                  });
                  window.addEventListener('unhandledrejection', function(e){
                    var r = e.reason;
                    send('PROMISE-REJECT: ' + (r && r.message ? r.message : String(r)));
                  });
                })();
                "#,
            );
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}