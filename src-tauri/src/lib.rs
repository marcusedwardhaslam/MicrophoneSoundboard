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
            let handle: tauri::AppHandle = app.handle().clone();
            app.manage(AppState::new(handle.clone()));

            // System tray
            let show =
                tauri::menu::MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let mute = tauri::menu::MenuItem::with_id(app, "mute", "Mute Mic", true, None::<&str>)?;
            let quit = tauri::menu::MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = tauri::menu::Menu::with_items(app, &[&show, &mute, &quit])?;

            tauri::tray::TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            w.show().ok();
                            w.set_focus().ok();
                        }
                    }
                    "mute" => {
                        let state = app.state::<AppState>();
                        state
                            .audio
                            .send(crate::audio::AudioCommand::SetMicMuted(true));
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        button_state: tauri::tray::MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            w.show().ok();
                            w.set_focus().ok();
                        }
                    }
                })
                .build(app)?;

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
            commands::set_monitor_volume,
            commands::set_monitor_device,
            commands::set_input_device,
            commands::set_output_device,
            commands::get_input_devices,
            commands::get_output_devices,
            commands::trigger_sound,
            commands::set_mic_muted,
            commands::check_virtual_device,
            commands::setup_linux_device,
            commands::register_hotkey,
            commands::unregister_hotkey,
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
