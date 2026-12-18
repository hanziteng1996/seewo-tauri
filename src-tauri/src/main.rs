#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;
use tauri::{Manager, Runtime, WebviewUrl, WebviewWindow, WindowEvent};
use url::Url;
use base64::{engine::general_purpose, Engine as _};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use std::sync::Arc;
use uuid::Uuid;

const TARGET_URL: &str = "https://enweb3.seewo.com/";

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

#[derive(Debug, Serialize, Deserialize)]
struct SystemInfo {
    platform: String,
    arch: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct FontList {
    fonts: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct IpcRequest {
    channel: String,
    data: serde_json::Value,
}

struct AppState {
    pending_export_path: Mutex<Option<PathBuf>>,
}

#[tauri::command]
async fn open_local_courseware() -> Result<Option<String>, String> {
    Ok(None)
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
    if let Some(window) = app.get_webview_window("main") {
        window.eval(&format!("window.open('{}', '_blank')", url)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn open_editing_export_dialog(app: tauri::AppHandle, data: ExportDialogData) -> Result<Option<String>, String> {
    Ok(None)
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

    let path = PathBuf::from(&file_path);
    if !path.exists() {
        return Ok(None);
    }

    let content = std::fs::read(&path).map_err(|e| e.to_string())?;
    Ok(Some(general_purpose::STANDARD.encode(content)))
}

#[tauri::command]
async fn write_file(app: tauri::AppHandle, data: WriteFileData) -> Result<bool, String> {
    if data.path.is_empty() {
        return Ok(false);
    }

    let path = PathBuf::from(&data.path);

    if data.is_binary.unwrap_or(false) {
        let decoded = general_purpose::STANDARD.decode(&data.content).map_err(|e| e.to_string())?;
        std::fs::write(&path, &decoded).map_err(|e| e.to_string())?;
    } else {
        std::fs::write(&path, &data.content).map_err(|e| e.to_string())?;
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
        window.navigate(WebviewUrl::External(TARGET_URL.parse::<Url>().map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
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
async fn ipc_request(channel: String, data: serde_json::Value) -> Result<serde_json::Value, String> {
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
    window.eval("window.print()").map_err(|e| e.to_string())
}

#[tauri::command]
async fn re_login(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.navigate(WebviewUrl::External(TARGET_URL.parse::<Url>().map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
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
    let window = tauri::WebviewWindowBuilder::new(
        app,
        format!("child-{}", Uuid::new_v4()),
        WebviewUrl::External(url.parse::<Url>().map_err(|e| e.to_string())?)
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .decorations(true)
    .build()
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = Arc::new(AppState {
        pending_export_path: Mutex::new(None),
    });

    tauri::Builder::default()
        .manage(app_state)
        .setup(|app| {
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