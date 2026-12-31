// Pas de console Windows en plus de la fenêtre dans la version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod i18n;
mod progress;
mod save;
mod zones;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::Watching::default())
        .invoke_handler(tauri::generate_handler![
            commands::detect_folders,
            commands::read_folder,
            commands::watch_folder,
            commands::read_progress,
            commands::ui_texts,
            commands::languages,
            commands::quit
        ])
        .run(tauri::generate_context!())
        .expect("impossible de lancer SilkTrack");
}
