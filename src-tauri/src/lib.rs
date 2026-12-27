mod calculator;
mod clipboard;
mod game_data;
mod models;
mod ocr;
mod ocr_worker;
mod skills;
#[cfg(test)]
mod snapshot_consistency_tests;
mod storage;

use std::io;

use models::{AppData, Character, OcrRecognition, UpgradePlan};
use storage::PersistentStore;
use tauri::{Manager, State};

#[tauri::command]
fn get_app_data(store: State<'_, PersistentStore>) -> Result<AppData, String> {
    store.snapshot()
}

#[tauri::command]
fn add_character(store: State<'_, PersistentStore>) -> Result<AppData, String> {
    store.add_character()
}

#[tauri::command]
fn add_demo_character(store: State<'_, PersistentStore>) -> Result<AppData, String> {
    store.add_demo_character()
}

#[tauri::command]
fn delete_character(id: String, store: State<'_, PersistentStore>) -> Result<AppData, String> {
    store.delete_character(&id)
}

#[tauri::command]
fn select_character(id: String, store: State<'_, PersistentStore>) -> Result<AppData, String> {
    store.select_character(&id)
}

#[tauri::command]
fn save_character(
    character: Character,
    store: State<'_, PersistentStore>,
) -> Result<AppData, String> {
    store.save_character(character)
}

#[tauri::command]
fn calculate_plan(character: Character) -> Result<UpgradePlan, String> {
    calculator::calculate_plan(&character)
}

#[tauri::command]
async fn recognize_screenshot(path: String, kind: String) -> Result<OcrRecognition, String> {
    tauri::async_runtime::spawn_blocking(move || ocr_worker::recognize_screenshot(&path, &kind))
        .await
        .map_err(|error| format!("截图识别任务异常：{error}"))?
}

#[tauri::command]
async fn recognize_clipboard(kind: Option<String>) -> Result<OcrRecognition, String> {
    tauri::async_runtime::spawn_blocking(move || ocr_worker::recognize_clipboard(kind.as_deref()))
        .await
        .map_err(|error| format!("剪贴板截图识别任务异常：{error}"))?
}

/// Handles the hidden `--ocr-worker` mode before Tauri creates any window.
pub fn run_ocr_worker_if_requested() -> bool {
    ocr_worker::run_if_requested()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| io::Error::other(format!("无法定位应用数据目录：{error}")))?;
            let store =
                PersistentStore::load(data_dir.join("data.json")).map_err(io::Error::other)?;
            println!("local data: {}", store.path().display());
            app.manage(store);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_data,
            add_character,
            add_demo_character,
            delete_character,
            select_character,
            save_character,
            calculate_plan,
            recognize_screenshot,
            recognize_clipboard,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run 梦幻成长账本");
}
