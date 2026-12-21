#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, Runtime, WebviewWindow, WindowEvent,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::FileSystemExt;
use tauri_plugin_opener::OpenerExt;
use base64::{engine::general_purpose, Engine as _};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use uuid::Uuid;
use url::Url;

const TARGET_URL: &str = "https://enweb3.seewo.com/";

/// 路径白名单校验：仅允许在 $DOWNLOAD / $DOCUMENT / $DESKTOP 下读写。
/// 用 canonicalize + 前缀匹配，防止 `../` 穿越。
fn is_path_allowed(app: &tauri::AppHandle, raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    let p = PathBuf::from(raw);
    let Ok(canonical) = p.canonicalize() else {
        return false;
    };
    let roots: Vec<std::path::PathBuf> = vec![
        app.path().download_dir().ok(),
        app.path().document_dir().ok(),
        app.path().desktop_dir().ok(),
    ]
    .into_iter()
    .filter_map(|r| r)
    .filter_map(|r| r.canonicalize().ok())
    .collect();
    roots.iter().any(|root| canonical.starts_with(root))
}

/// 仅允许 seewo.com 子域 + github.com（updater 检查）通过 open_external。
/// 其它 URL 直接拒绝，避免 shell 劫持。
fn is_allowed_external_url(raw: &str) -> bool {
    Url::parse(raw)
        .map(|u| {
            let host = u.host_str().unwrap_or("");
            u.scheme() == "https" && (host.ends_with("seewo.com") || host == "github.com")
        })
        .unwrap_or(false)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenCoursewareData {
    id: Option<String>,
    parent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TeachingPlanData {
    uid: Option<String>,
    group_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ExportDialogData {
    filename: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ResizeConfig {
    width: Option<u32>,
    height: Option<u32>,
    size: Option<SizeConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct SizeConfig {
    width: u32,
    height: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct WriteFileData {
    path: String,
    content: String,
    is_binary: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct WriteFileDataAlt {
    path: String,
    content: serde_json::Value,
    is_binary: Option<bool>,
}

struct AppState {
    pending_export_path: Mutex<Option<PathBuf>>,
}

#[tauri::command]
async fn open_local_courseware(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let file_path = app.dialog()
        .file()
        .add_filter("希沃课件", &["enbx"])
        .add_filter("PPT 课件", &["pptx", "ppt"])
        .set_title("导入课件")
        .pick_file()
        .await
        .map_err(|e| e.to_string())?;

    Ok(file_path.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
async fn open_courseware(app: tauri::AppHandle, data: OpenCoursewareData) -> Result<(), String> {
    let url = if let Some(id) = data.id {
        format!("{}editing/web?ddtab=true#enbxId/{}", TARGET_URL, id)
    } else if let Some(parent_id) = data.parent_id {
        format!("{}courseware/newCourseware?parentId={}&type=web&ddtab=true", TARGET_URL, parent_id)
    } else {
        format!("{}courseware/newCourseware?type=web&ddtab=true", TARGET_URL)
    };

    create_child_window(&app, &url).await
}

#[tauri::command]
async fn new_courseware_template(app: tauri::AppHandle, data: OpenCoursewareData) -> Result<(), String> {
    let url = if let Some(parent_id) = data.parent_id {
        format!("{}courseware/newCourseware?parentId={}&type=web&ddtab=true", TARGET_URL, parent_id)
    } else {
        format!("{}courseware/newCourseware?type=web&ddtab=true", TARGET_URL)
    };

    create_child_window(&app, &url).await
}

#[tauri::command]
async fn new_teaching_plan_template(app: tauri::AppHandle, data: TeachingPlanData) -> Result<(), String> {
    let url = if let Some(group_id) = data.group_id {
        format!("{}teaching-plan/create?group_id={}", TARGET_URL, group_id)
    } else {
        format!("{}teaching-plan/create", TARGET_URL)
    };

    create_child_window(&app, &url).await
}

#[tauri::command]
async fn open_teaching_plan(app: tauri::AppHandle, data: TeachingPlanData) -> Result<(), String> {
    let url = if let Some(uid) = data.uid {
        format!("{}teaching-plan/edit/{}", TARGET_URL, uid)
    } else {
        format!("{}teaching-plan/create", TARGET_URL)
    };

    create_child_window(&app, &url).await
}

#[tauri::command]
async fn open_external(app: tauri::AppHandle, url: String) -> Result<(), String> {
    // 白名单：仅允许 https + seewo.com / github.com 子域
    if !is_allowed_external_url(&url) {
        return Err(format!("外部链接不在白名单内，已拒绝: {}", url));
    }
    app.opener()
        .open_url(url, None::<String>)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn open_editing_export_dialog(app: tauri::AppHandle, data: ExportDialogData) -> Result<Option<String>, String> {
    let filename = data.filename.unwrap_or_else(|| "courseware".to_string());

    let file_path = app.dialog()
        .file()
        .set_title("导出课件")
        .set_file_name(&filename)
        .add_filter("希沃课件 (.enbx)", &["enbx"])
        .add_filter("PowerPoint (.pptx)", &["pptx"])
        .add_filter("PDF (.pdf)", &["pdf"])
        .add_filter("图片 (.png)", &["png"])
        .save_file()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(path) = file_path {
        let path_str = path.to_string_lossy().to_string();
        let mut state = app.state::<Arc<AppState>>();
        let mut pending = state.pending_export_path.lock().await;
        *pending = Some(path.clone());
        Ok(Some(path_str))
    } else {
        Ok(None)
    }
}

#[tauri::command]
async fn exit_app(app: tauri::AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn toggle_fullscreen(window: tauri::WebviewWindow, flag: bool) -> Result<(), String> {
    window.set_fullscreen(flag).map_err(|e| e.to_string())
}

#[tauri::command]
async fn resize_window(window: tauri::WebviewWindow, config: ResizeConfig) -> Result<(), String> {
    if let Some(width) = config.width {
        if let Some(height) = config.height {
            window.set_size(tauri::Size::Physical(tauri::PhysicalSize { width, height })).map_err(|e| e.to_string())?;
        }
    } else if let Some(size) = config.size {
        window.set_size(tauri::Size::Physical(tauri::PhysicalSize { width: size.width, height: size.height })).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_resizable(window: tauri::WebviewWindow, resizable: bool) -> Result<(), String> {
    window.set_resizable(resizable).map_err(|e| e.to_string())
}

#[tauri::command]
async fn show_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
async fn memorize_window(_window: tauri::WebviewWindow) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn reset_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.set_size(tauri::Size::Physical(tauri::PhysicalSize { width: 1280, height: 800 })).map_err(|e| e.to_string())
}

#[tauri::command]
async fn handle_get_file(app: tauri::AppHandle, file_path: String) -> Result<Option<String>, String> {
    if file_path.is_empty() {
        return Ok(None);
    }
    // 白名单校验：只允许 $DOWNLOAD / $DOCUMENT / $DESKTOP 下的文件
    if !is_path_allowed(&app, &file_path) {
        return Err("路径不在白名单内，已拒绝读取".to_string());
    }

    let path = PathBuf::from(&file_path);
    if !path.exists() {
        return Ok(None);
    }

    let content = app.fs()
        .read_file(&path)
        .await
        .map_err(|e| e.to_string())?;

    Ok(Some(general_purpose::STANDARD.encode(content)))
}

#[tauri::command]
async fn write_file(app: tauri::AppHandle, data: WriteFileData) -> Result<bool, String> {
    if data.path.is_empty() {
        return Ok(false);
    }
    // 白名单校验：只允许 $DOWNLOAD / $DOCUMENT / $DESKTOP 下的文件
    if !is_path_allowed(&app, &data.path) {
        return Err("路径不在白名单内，已拒绝写入".to_string());
    }

    let path = PathBuf::from(&data.path);

    if data.is_binary.unwrap_or(false) {
        let decoded = general_purpose::STANDARD.decode(&data.content).map_err(|e| e.to_string())?;
        app.fs()
            .write_binary_file(&path, &decoded)
            .await
            .map_err(|e| e.to_string())?;
    } else {
        app.fs()
            .write_text_file(&path, &data.content)
            .await
            .map_err(|e| e.to_string())?;
    }

    Ok(true)
}

#[tauri::command]
async fn write_file_alt(app: tauri::AppHandle, data: WriteFileDataAlt) -> Result<bool, String> {
    write_file(app, WriteFileData {
        path: data.path,
        content: data.content.to_string(),
        is_binary: data.is_binary,
    }).await
}

#[tauri::command]
async fn cancel_download() -> Result<bool, String> {
    Ok(true)
}

#[tauri::command]
async fn get_media_sources() -> Result<Vec<String>, String> {
    Ok(vec![])
}

#[tauri::command]
async fn sso_logout(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.navigate(TARGET_URL).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn get_login_info() -> Result<Option<String>, String> {
    Ok(None)
}

#[tauri::command]
async fn get_login_info_by_uid() -> Result<Option<String>, String> {
    Ok(None)
}

#[tauri::command]
async fn ipc_request(channel: String, _data: serde_json::Value) -> Result<serde_json::Value, String> {
    match channel.as_str() {
        "GetIsInDisplayBoardMode" => Ok(serde_json::json!(false)),
        "GetSystemInfo" => Ok(serde_json::json!({
            "platform": "win32",
            "arch": "arm64"
        })),
        "GetFontList" => Ok(serde_json::json!([])),
        "GetOpsInfo" | "GetSandboxInfo" => Ok(serde_json::json!({})),
        _ => Ok(serde_json::json!(null)),
    }
}

#[tauri::command]
async fn print_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.print().map_err(|e| e.to_string())
}

#[tauri::command]
async fn re_login(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.navigate(TARGET_URL).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn disable_tabs_head() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn unauthorized() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn update_tab_title() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn update_teaching_plan() -> Result<(), String> {
    Ok(())
}

async fn create_child_window<R: Runtime>(app: &tauri::AppHandle<R>, url: &str) -> Result<(), String> {
    let _ = tauri::WebviewWindowBuilder::new(
        app,
        format!("child-{}", Uuid::new_v4()),
        tauri::WebviewUrl::External(url.parse().map_err(|e| e.to_string())?)
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .decorations(true)
    .build()
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn setup_tray<R: Runtime>(app: &tauri::AppHandle<R>) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().cloned().unwrap())
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = Arc::new(AppState {
        pending_export_path: Mutex::new(None),
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard::init())
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_path::init())
        .plugin(tauri_plugin_tray_icon::init())
        .manage(app_state)
        .setup(|app| {
            setup_tray(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_local_courseware,
            open_courseware,
            new_courseware_template,
            new_teaching_plan_template,
            open_teaching_plan,
            open_external,
            open_editing_export_dialog,
            exit_app,
            toggle_fullscreen,
            resize_window,
            set_resizable,
            show_window,
            memorize_window,
            reset_window,
            handle_get_file,
            write_file,
            write_file_alt,
            cancel_download,
            get_media_sources,
            sso_logout,
            get_login_info,
            get_login_info_by_uid,
            ipc_request,
            print_window,
            re_login,
            disable_tabs_head,
            unauthorized,
            update_tab_title,
            update_teaching_plan,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
