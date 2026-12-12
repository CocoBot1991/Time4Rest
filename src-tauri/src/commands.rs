//! Tauri IPC commands. Names and payloads follow `AGENTS.md` §3.4 exactly;
//! `get_shortcut_status` is an additive read-only helper for the inline
//! conflict hint in the settings panel.

use tauri::{AppHandle, State, WebviewWindow};

use crate::{
    actions, autostart,
    config::AppConfig,
    hotkey::{self, ShortcutStatus},
    state::AppState,
    timer::TimerSnapshot,
    tray, window,
};

#[tauri::command]
pub fn get_state(app: AppHandle) -> TimerSnapshot {
    actions::current_snapshot(&app)
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.lock().config.clone()
}

#[tauri::command]
pub fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    patch: AppConfig,
) -> Result<AppConfig, String> {
    let config = patch.normalized();
    let (previous, shortcut_status) = {
        let core = state.lock();
        (core.config.clone(), core.shortcut_status.clone())
    };
    hotkey::update(&app, &previous, &config, &shortcut_status, |status| {
        let mut core = state.lock();
        core.update_config(config.clone())
            .map_err(|error| error.to_string())?;
        core.shortcut_status = status;
        hotkey::retain_pressed_bindings(&mut core);
        Ok(())
    })?;

    if previous.launch_at_login != config.launch_at_login {
        autostart::apply(&app, config.launch_at_login);
    }
    let snapshot = actions::current_snapshot(&app);
    let _ = window::reposition_if_needed(&app, &config, &snapshot);

    actions::emit_config(&app, &config);
    actions::emit_tick(&app, &snapshot);
    tray::sync(&app);

    Ok(config)
}

#[tauri::command]
pub fn reset_timer(app: AppHandle) -> TimerSnapshot {
    actions::reset_timer(&app)
}

#[tauri::command]
pub fn toggle_pause(app: AppHandle) -> TimerSnapshot {
    actions::toggle_pause(&app)
}

#[tauri::command]
pub fn toggle_visibility(app: AppHandle) -> TimerSnapshot {
    actions::toggle_visibility(&app)
}

#[tauri::command]
pub fn set_shortcut_recording(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    recording: bool,
    session: Option<u64>,
) -> Result<ShortcutStatus, String> {
    if window.label() != "settings" {
        return Err("Shortcut recording requires the settings window".into());
    }
    if recording && !hotkey::settings_focused(&app) {
        return Err("Shortcut recording requires focus".into());
    }
    let mut core = state.lock();
    if recording {
        if !core.begin_shortcut_recording(session) {
            return Err("Shortcut recording already ended".into());
        }
    } else {
        core.finish_shortcut_recording(session);
    }
    Ok(core.shortcut_status.clone())
}

#[tauri::command]
pub fn hide_settings_window(app: AppHandle) {
    hotkey::cancel_recording(&app);
    window::hide_settings(&app);
}

#[tauri::command]
pub fn get_shortcut_status(state: State<'_, AppState>) -> ShortcutStatus {
    state.lock().shortcut_status.clone()
}
