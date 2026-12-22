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
    log_msg("=== Seewo Tauri started (hook-v2) ===");
    tauri::Builder::default()
        .on_page_load(|window, payload| {
            let url = payload.url();
            let ev = format!("{:?}", payload.event());
            log_msg(&format!("[PAGE] {} {}", ev, url));
            // Finished 阶段注入 JS 钩子（JS 运行时已就绪）
            if ev == "Finished" {
                let _ = window.eval(
                    r#"
                    (function(){
                      function install(){
                        if (window.__seewoHookV2) return;
                        window.__seewoHookV2 = true;
                        function dump(){
                          var arr = JSON.parse(sessionStorage.getItem('__seewoLog') || '[]');
                          var out = arr.map(function(m){ return '[JS] ' + m; }).join('\n');
                          if (out) {
                            try {
                              // 通过 Tauri IPC 上报（withGlobalTauri 已注入 __TAURI__）
                              if (window.__TAURI__ && window.__TAURI__.event) {
                                window.__TAURI__.event.emit('seewo-log-batch', out);
                              }
                            } catch(e){}
                            sessionStorage.removeItem('__seewoLog');
                          }
                        }
                        function send(msg){
                          try {
                            var arr = JSON.parse(sessionStorage.getItem('__seewoLog') || '[]');
                            arr.push(msg);
                            sessionStorage.setItem('__seewoLog', JSON.stringify(arr));
                            dump();
                          } catch(e){}
                        }
                        send('[HOOK-OK] tauri=' + (window.__TAURI__ ? 'yes' : 'no')
                            + ' windowOpen=' + (typeof window.open === 'function' ? 'func' : typeof window.open));
                        window.addEventListener('error', function(e){
                          var src = e.message || '';
                          if (e.filename) src += ' @ ' + e.filename + ':' + e.lineno;
                          send('JS-ERROR: ' + src);
                        });
                        window.addEventListener('unhandledrejection', function(e){
                          var r = e.reason;
                          send('PROMISE-REJECT: ' + (r && r.message ? r.message : String(r)));
                        });
                        var origOpen = window.open;
                        window.open = function(){
                          var msg = '[OPEN-CALL] ' + Array.prototype.join.call(arguments, ' ');
                          try { send(msg); } catch(e){}
                          var r;
                          try { r = origOpen.apply(window, arguments); }
                          catch(e){ try { send('[OPEN-THROW] ' + e); } catch(_){} return null; }
                          try { send('[OPEN-RET] ' + (r ? 'handle' : 'null-BLOCKED')); } catch(e){}
                          return r;
                        };
                      }
                      var tries = 0;
                      var timer = setInterval(function(){
                        if (document.readyState === 'complete' || tries++ > 50) {
                          clearInterval(timer); install();
                        }
                      }, 200);
                    })();
                    "#,
                );
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}