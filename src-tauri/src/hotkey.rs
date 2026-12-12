//! Global shortcut registration with silent degradation.
//!
//! Registration failures (another app owns the combination, the accelerator is
//! malformed, ...) are stored in [`ShortcutStatus`] so the settings panel can
//! show a non-intrusive inline hint. Nothing is ever surfaced as a dialog.

use std::str::FromStr;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::{
    actions,
    config::AppConfig,
    state::{AppState, CoreState},
};

#[cfg(target_os = "macos")]
pub mod macos;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    Reset,
    ToggleVisibility,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutStatus {
    pub reset_registered: bool,
    pub toggle_registered: bool,
    pub reset_error: Option<String>,
    pub toggle_error: Option<String>,
}

fn configured(config: &AppConfig) -> [&str; 2] {
    [&config.reset_shortcut, &config.toggle_hide_shortcut]
}

fn registered(config: &AppConfig, status: &ShortcutStatus) -> [Option<Shortcut>; 2] {
    [
        status
            .reset_registered
            .then(|| parse_shortcut(&config.reset_shortcut).ok())
            .flatten(),
        status
            .toggle_registered
            .then(|| parse_shortcut(&config.toggle_hide_shortcut).ok())
            .flatten(),
    ]
}

pub fn retain_pressed_bindings(core: &mut CoreState) {
    let active = registered(&core.config, &core.shortcut_status);
    core.pressed_shortcuts
        .retain(|id| active.iter().flatten().any(|shortcut| shortcut.id() == *id));
}

fn registration_status([reset, toggle]: [Result<(), String>; 2]) -> ShortcutStatus {
    ShortcutStatus {
        reset_registered: reset.is_ok(),
        toggle_registered: toggle.is_ok(),
        reset_error: reset.err(),
        toggle_error: toggle.err(),
    }
}

pub fn install(app: &AppHandle, config: &AppConfig) -> ShortcutStatus {
    let [reset, toggle] = configured(config).map(parse_shortcut);
    let duplicate = matches!((&reset, &toggle), (Ok(a), Ok(b)) if a.id() == b.id());
    let register = |shortcut| set_registered(app, shortcut, true);
    registration_status([
        reset.and_then(register),
        if duplicate {
            Err("Shortcut already assigned".into())
        } else {
            toggle.and_then(register)
        },
    ])
}

pub fn update(
    app: &AppHandle,
    before: &AppConfig,
    after: &AppConfig,
    status: &ShortcutStatus,
    save: impl FnOnce(ShortcutStatus) -> Result<(), String>,
) -> Result<(), String> {
    update_registrations(
        before,
        after,
        status,
        |shortcut, enabled| set_registered(app, shortcut, enabled),
        save,
    )
}

fn set_registered(app: &AppHandle, shortcut: Shortcut, enabled: bool) -> Result<(), String> {
    // Carbon can report shared registration as successful even though an
    // exclusive owner receives every press. Media keys still use the plugin's
    // existing path, as they have no Carbon key code.
    #[cfg(target_os = "macos")]
    if let Some(key_code) = macos::key_code(shortcut.key) {
        return macos::set_registered(shortcut, key_code, enabled)
            .map_err(|error| error.to_string());
    }

    let manager = app.global_shortcut();
    let result = if enabled {
        manager.register(shortcut)
    } else {
        manager.unregister(shortcut)
    };
    result.map_err(|error| error.to_string())
}

/// Acquire new chords and save before releasing the old ones. Existing native
/// registrations can also be reused in place when the two actions swap chords.
fn update_registrations(
    before: &AppConfig,
    after: &AppConfig,
    status: &ShortcutStatus,
    mut set_registered: impl FnMut(Shortcut, bool) -> Result<(), String>,
    save: impl FnOnce(ShortcutStatus) -> Result<(), String>,
) -> Result<(), String> {
    let old = configured(before);
    let new = configured(after);
    let changed = [old[0] != new[0], old[1] != new[1]];
    if changed == [false, false] {
        return save(status.clone());
    }

    let desired = new.map(parse_shortcut);
    for (index, candidate) in desired.iter().enumerate() {
        if changed[index] {
            candidate.as_ref().map_err(|error| error.clone())?;
        }
    }
    if matches!(&desired, [Ok(a), Ok(b)] if a.id() == b.id()) {
        return Err("两个操作不能使用相同快捷键。".into());
    }

    let active = registered(before, status);
    let mut added = Vec::new();
    let results = desired.each_ref().map(|binding| match binding {
        Ok(shortcut) if active.contains(&Some(*shortcut)) => Ok(()),
        Ok(shortcut) => set_registered(*shortcut, true).map(|()| added.push(*shortcut)),
        Err(error) => Err(error.clone()),
    });
    let saved = if (0..2).any(|index| changed[index] && results[index].is_err()) {
        Err("快捷键未保存，可能已被系统或其他应用占用。".into())
    } else {
        save(registration_status(results))
    };
    if let Err(error) = saved {
        for shortcut in added {
            let _ = set_registered(shortcut, false);
        }
        return Err(error);
    }

    for shortcut in active.into_iter().flatten() {
        if !desired.contains(&Ok(shortcut)) {
            let _ = set_registered(shortcut, false);
        }
    }
    Ok(())
}

pub fn settings_focused(app: &AppHandle) -> bool {
    app.get_webview_window("settings").is_some_and(|window| {
        window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false)
    })
}

pub fn cancel_recording(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        let session = state.lock().shortcut_recording.take();
        if let Some(session) = session {
            let _ = app.emit_to("settings", "shortcut:recording-ended", session);
        }
    }
}

pub fn handle_event(app: &AppHandle, shortcut: Shortcut, event_state: ShortcutState) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(state) = handle.try_state::<AppState>() {
            let pressed = {
                let mut core = state.lock();
                if event_state == ShortcutState::Released {
                    core.pressed_shortcuts.remove(&shortcut.id());
                    return;
                }
                if !core.pressed_shortcuts.insert(shortcut.id()) {
                    return;
                }
                let bindings = registered(&core.config, &core.shortcut_status);
                bindings
                    .iter()
                    .position(|binding| *binding == Some(shortcut))
                    .map(|index| {
                        (
                            index,
                            configured(&core.config)[index].to_owned(),
                            core.shortcut_recording,
                        )
                    })
            };
            if let Some((index, accelerator, session)) = pressed {
                if let Some(session) = session.filter(|_| settings_focused(&handle)) {
                    let _ = handle.emit_to(
                        "settings",
                        "shortcut:captured",
                        serde_json::json!({ "session": session, "accelerator": accelerator }),
                    );
                } else {
                    cancel_recording(&handle);
                    let action = [ShortcutAction::Reset, ShortcutAction::ToggleVisibility][index];
                    actions::handle_shortcut(&handle, action);
                }
            }
        }
    });
}

fn parse_shortcut(accelerator: &str) -> Result<Shortcut, String> {
    let shortcut = Shortcut::from_str(accelerator).map_err(|error| error.to_string())?;
    if (shortcut.mods - Modifiers::SHIFT).is_empty() {
        return Err("快捷键需包含 Command、Control 或 Alt。".into());
    }
    if cfg!(target_os = "macos")
        && shortcut.mods.contains(Modifiers::ALT)
        && !shortcut
            .mods
            .intersects(Modifiers::CONTROL | Modifiers::SUPER | Modifiers::META)
        && {
            let key = shortcut.key.to_string();
            key.starts_with("Key")
                || key.starts_with("Digit")
                || key.starts_with("Numpad")
                || matches!(
                    key.as_str(),
                    "Space"
                        | "Comma"
                        | "Period"
                        | "Slash"
                        | "Semicolon"
                        | "Quote"
                        | "BracketLeft"
                        | "BracketRight"
                        | "Backslash"
                        | "Minus"
                        | "Equal"
                        | "Backquote"
                        | "IntlBackslash"
                        | "IntlRo"
                        | "IntlYen"
                )
        }
    {
        return Err("Option 加字母、数字或标点用于输入字符，请再加 Command 或 Control。".into());
    }
    Ok(shortcut)
}

/// Human-readable accelerator for tray menu rows.
pub fn display_shortcut(accelerator: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        accelerator
            .replace("CommandOrControl", "⌘")
            .replace("CommandOrCtrl", "⌘")
            .replace("CmdOrCtrl", "⌘")
            .replace("Control", "⌃")
            .replace("Ctrl", "⌃")
            .replace("Option", "⌥")
            .replace("Alt", "⌥")
            .replace("Shift", "⇧")
            .replace('+', "")
    }
    #[cfg(not(target_os = "macos"))]
    {
        accelerator
            .replace("CommandOrControl", "Ctrl")
            .replace("CommandOrCtrl", "Ctrl")
            .replace("CmdOrCtrl", "Ctrl")
            .replace("Command", "Win")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn both_registered() -> ShortcutStatus {
        ShortcutStatus {
            reset_registered: true,
            toggle_registered: true,
            ..ShortcutStatus::default()
        }
    }

    #[test]
    fn option_typing_is_rejected_on_macos() {
        for shortcut in [
            "Option+E",
            "Alt+Shift+N",
            "Alt+Digit1",
            "Option+Comma",
            "Alt+Space",
        ] {
            assert_eq!(
                parse_shortcut(shortcut).is_err(),
                cfg!(target_os = "macos"),
                "{shortcut}"
            );
        }
        for shortcut in ["Command+Option+E", "Control+Alt+E", "Alt+F8"] {
            assert!(parse_shortcut(shortcut).is_ok(), "{shortcut}");
        }
    }

    #[test]
    fn duplicate_alias_and_unsafe_changes_never_touch_disk_or_native_bindings() {
        let before = AppConfig::default();
        let duplicate = if cfg!(target_os = "macos") {
            "Cmd+Shift+KeyR"
        } else {
            "Ctrl+Shift+KeyR"
        };
        for candidate in [duplicate, "R", "Shift+R"] {
            let after = AppConfig {
                toggle_hide_shortcut: candidate.into(),
                ..before.clone()
            };
            let result = update_registrations(
                &before,
                &after,
                &both_registered(),
                |_, _| panic!("invalid shortcut changed native ownership"),
                |_| panic!("invalid shortcut reached disk"),
            );
            assert!(result.is_err(), "{candidate}");
        }
    }

    #[test]
    fn failed_native_registration_or_persistence_keeps_both_previous_chords() {
        let before = AppConfig::default();
        let after = AppConfig {
            reset_shortcut: "Ctrl+Alt+F7".into(),
            toggle_hide_shortcut: "Ctrl+Alt+F8".into(),
            ..before.clone()
        };
        let old: HashSet<_> = configured(&before)
            .map(|chord| parse_shortcut(chord).unwrap())
            .into();
        let busy = parse_shortcut(&after.toggle_hide_shortcut).unwrap();
        for occupied in [true, false] {
            let mut native = old.clone();
            let result = update_registrations(
                &before,
                &after,
                &both_registered(),
                |chord, enabled| {
                    if enabled {
                        if occupied && chord == busy {
                            return Err("occupied".into());
                        }
                        assert!(native.insert(chord));
                    } else {
                        assert!(native.remove(&chord));
                    }
                    Ok(())
                },
                |_| {
                    assert!(!occupied);
                    Err("disk write failed".into())
                },
            );
            assert!(result.is_err());
            assert_eq!(native, old);
        }
    }

    #[test]
    fn swapping_valid_chords_and_unrelated_saves_keep_native_ownership() {
        let before = AppConfig::default();
        for after in [
            AppConfig {
                opacity: 0.5,
                ..before.clone()
            },
            AppConfig {
                reset_shortcut: before.toggle_hide_shortcut.clone(),
                toggle_hide_shortcut: before.reset_shortcut.clone(),
                ..before.clone()
            },
        ] {
            let result = update_registrations(
                &before,
                &after,
                &both_registered(),
                |_, _| panic!("an owned shortcut was unnecessarily released or re-acquired"),
                |status| {
                    assert_eq!(status, both_registered());
                    Ok(())
                },
            );
            result.unwrap();
        }
    }

    #[test]
    fn global_shortcuts_cannot_capture_plain_typing() {
        for shortcut in ["R", "Space", "Shift+R", "Shift+Space", "Unknown+R"] {
            assert!(parse_shortcut(shortcut).is_err(), "{shortcut}");
        }
        assert!(parse_shortcut(crate::config::DEFAULT_RESET_SHORTCUT).is_ok());
        assert!(parse_shortcut("Ctrl+Alt+R").is_ok());
        for shortcut in [
            "CommandOrControl+Shift+Up",
            "CommandOrControl+Shift+Comma",
            "Control+Alt+ArrowLeft",
            "Alt+F8",
        ] {
            assert!(parse_shortcut(shortcut).is_ok(), "{shortcut}");
        }
    }

    #[test]
    fn display_shortcut_is_compact_and_keeps_the_key() {
        let rendered = display_shortcut("CommandOrControl+Shift+R");
        assert!(rendered.contains('R'), "rendered: {rendered}");
        assert!(
            !rendered.contains("CommandOrControl"),
            "rendered: {rendered}"
        );
        #[cfg(target_os = "macos")]
        assert_eq!(rendered, "⌘⇧R");
        #[cfg(not(target_os = "macos"))]
        assert_eq!(rendered, "Ctrl+Shift+R");
    }
}
