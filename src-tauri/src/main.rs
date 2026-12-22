#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use serde::{Deserialize, Serialize};
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, WebviewUrl, ShellExt};
use tauri_plugin_dialog::DialogExt;
use url::Url;

const TARGET_URL: &str = "https://enweb3.seewo.com/";

#[derive(Debug, Serialize, Deserialize)]
struct OpenCoursewareRequest {
    data: OpenCoursewareData,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenCoursewareData {
    id: Option<String>,
    parent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NewCoursewareTemplateRequest {
    data: NewCoursewareTemplateData,
}

#[derive(Debug, Serialize, Deserialize)]
struct NewCoursewareTemplateData {
    parent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NewTeachingPlanTemplateRequest {
    data: NewTeachingPlanTemplateData,
}

#[derive(Debug, Serialize, Deserialize)]
struct NewTeachingPlanTemplateData {
    group_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenTeachingPlanRequest {
    data: OpenTeachingPlanData,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenTeachingPlanData {
    uid: Option<String>,
    group_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenExternalRequest {
    url: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenLocalCoursewareRequest {}

#[tauri::command]
fn open_courseware(app: tauri::AppHandle, req: OpenCoursewareRequest) -> Result<(), String> {
    let data = req.data;
    let id = data.id.unwrap_or_default();
    let url = if id.is_empty() {
        format!("{}courseware/newCourseware?type=web&ddtab=true", TARGET_URL)
    } else {
        format!("{}editing/web?ddtab=true#enbxId/{}", TARGET_URL, id)
    };
    let label = format!("courseware-{}", id);
    WebviewWindowBuilder::new(
        &app,
        &label,
        WebviewUrl::External(url.parse::<Url>().map_err(|e| e.to_string())?),
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .build()
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn new_courseware_template(app: tauri::AppHandle, req: NewCoursewareTemplateRequest) -> Result<(), String> {
    let data = req.data;
    let parent_id = data.parent_id.unwrap_or_default();
    let url = if parent_id.is_empty() {
        format!("{}courseware/newCourseware?type=web&ddtab=true", TARGET_URL)
    } else {
        format!("{}courseware/newCourseware?parentId={}&type=web&ddtab=true", TARGET_URL, parent_id)
    };
    let label = format!("new-courseware-{}", parent_id);
    WebviewWindowBuilder::new(
        &app,
        &label,
        WebviewUrl::External(url.parse::<Url>().map_err(|e| e.to_string())?),
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .build()
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn new_teaching_plan_template(app: tauri::AppHandle, req: NewTeachingPlanTemplateRequest) -> Result<(), String> {
    let data = req.data;
    let group_id = data.group_id.unwrap_or_default();
    let url = if group_id.is_empty() {
        format!("{}teaching-plan/create", TARGET_URL)
    } else {
        format!("{}teaching-plan/create?group_id={}", TARGET_URL, group_id)
    };
    let label = format!("new-teaching-plan-{}", group_id);
    WebviewWindowBuilder::new(
        &app,
        &label,
        WebviewUrl::External(url.parse::<Url>().map_err(|e| e.to_string())?),
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .build()
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn open_teaching_plan(app: tauri::AppHandle, req: OpenTeachingPlanRequest) -> Result<(), String> {
    let data = req.data;
    let uid = data.uid.unwrap_or_default();
    let group_id = data.group_id.unwrap_or_default();
    let url = if uid.is_empty() {
        format!("{}teaching-plan/create", TARGET_URL)
    } else {
        format!("{}teaching-plan/edit/{}", TARGET_URL, uid)
    };
    let label = format!("teaching-plan-{}", uid);
    WebviewWindowBuilder::new(
        &app,
        &label,
        WebviewUrl::External(url.parse::<Url>().map_err(|e| e.to_string())?),
    )
    .title("希沃白板")
    .inner_size(1280.0, 800.0)
    .resizable(true)
    .build()
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn open_external(app: tauri::AppHandle, req: OpenExternalRequest) -> Result<(), String> {
    app.shell().open(&req.url, None).map_err(|e| e.to_string())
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
fn print_window(window: WebviewWindow) -> Result<(), String> {
    window.eval("window.print()").map_err(|e| e.to_string())
}

#[tauri::command]
fn re_login(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window
            .navigate(TARGET_URL.parse::<Url>().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            open_courseware,
            new_courseware_template,
            new_teaching_plan_template,
            open_teaching_plan,
            open_external,
            open_local_courseware,
            print_window,
            re_login,
            ipc_request,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}