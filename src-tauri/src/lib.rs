pub mod audio;
pub mod commands;
pub mod config;
pub mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
                window.set_focus().ok();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState::new(handle));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::add_page,
            commands::rename_page,
            commands::delete_page,
            commands::add_button,
            commands::update_button,
            commands::delete_button,
            commands::set_mic_level,
            commands::set_duck_factor,
            commands::set_master_level,
            commands::set_input_device,
            commands::set_output_device,
            commands::get_input_devices,
            commands::get_output_devices,
            commands::trigger_sound,
            commands::set_mic_muted,
            commands::check_virtual_device,
            commands::setup_linux_device,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().ok();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
