mod engine;
mod init;
mod frontend;
mod db;

use crate::db::DB;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Initialize DB on first access
            let _ = &*DB;
            tauri::async_runtime::block_on(init::init_db())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            frontend::create_application,
            frontend::create_http_action,
            frontend::create_ws_action,
            frontend::get_http_action,
            frontend::get_ws_action,
            frontend::get_sequence,
            frontend::create_sequence,
            frontend::get_applications,
            frontend::save_http_action
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}