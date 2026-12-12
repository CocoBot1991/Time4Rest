//! Exclusive Carbon registrations for keyboard shortcuts. The Tauri plugin's
//! shared mode can report success while an exclusive owner receives the events.

use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::c_void,
    io,
    mem::size_of,
    ptr::{null_mut, NonNull},
};

use objc2::MainThreadMarker;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

type EventRef = *mut c_void;
const KEYBOARD_EVENT: u32 = u32::from_be_bytes(*b"keyb");
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const HOTKEY_ID_TYPE: u32 = u32::from_be_bytes(*b"hkid");
const SIGNATURE: u32 = u32::from_be_bytes(*b"T4Rs");
const KEY_PRESSED: u32 = 5;
const KEY_RELEASED: u32 = 6;
const EXCLUSIVE: u32 = 1;
const NOT_HANDLED: i32 = -9874;

#[repr(C)]
struct EventType {
    class: u32,
    kind: u32,
}

#[repr(C)]
struct HotkeyId {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> EventRef;
    fn InstallEventHandler(
        target: EventRef,
        callback: unsafe extern "C" fn(EventRef, EventRef, EventRef) -> i32,
        count: usize,
        types: *const EventType,
        user_data: EventRef,
        handler: *mut EventRef,
    ) -> i32;
    fn RemoveEventHandler(handler: EventRef) -> i32;
    fn GetEventKind(event: EventRef) -> u32;
    fn GetEventParameter(
        event: EventRef,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        buffer_size: usize,
        actual_size: *mut usize,
        data: EventRef,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: HotkeyId,
        target: EventRef,
        options: u32,
        hotkey: *mut EventRef,
    ) -> i32;
    fn UnregisterEventHotKey(hotkey: EventRef) -> i32;
}

struct Registry {
    app: AppHandle,
    handler: NonNull<c_void>,
    hotkeys: HashMap<u32, (Shortcut, NonNull<c_void>)>,
}

thread_local! {
    static REGISTRY: RefCell<Option<Registry>> = const { RefCell::new(None) };
}

impl Drop for Registry {
    fn drop(&mut self) {
        // SAFETY: The registry is installed and dropped on the AppKit thread
        // and these are the handles returned by Carbon for this instance.
        unsafe {
            RemoveEventHandler(self.handler.as_ptr());
            for (_, reference) in self.hotkeys.values() {
                UnregisterEventHotKey(reference.as_ptr());
            }
        }
    }
}

pub fn initialize(app: &AppHandle) -> io::Result<()> {
    if MainThreadMarker::new().is_none() {
        return Err(io::Error::other("Carbon shortcuts require the main thread"));
    }
    let types = [KEY_PRESSED, KEY_RELEASED].map(|kind| EventType {
        class: KEYBOARD_EVENT,
        kind,
    });
    let mut handler = null_mut();
    // SAFETY: Carbon copies the event type array and the callback is static.
    carbon_result("InstallEventHandler", unsafe {
        InstallEventHandler(
            GetApplicationEventTarget(),
            handle_carbon_event,
            types.len(),
            types.as_ptr(),
            null_mut(),
            &mut handler,
        )
    })?;
    let handler =
        NonNull::new(handler).ok_or_else(|| io::Error::other("Missing Carbon event handler"))?;
    REGISTRY.with_borrow_mut(|registry| {
        *registry = Some(Registry {
            app: app.clone(),
            handler,
            hotkeys: HashMap::new(),
        });
    });
    Ok(())
}

pub fn shutdown() {
    let registry = REGISTRY.with_borrow_mut(Option::take);
    drop(registry);
}

pub fn set_registered(shortcut: Shortcut, code: u32, enabled: bool) -> io::Result<()> {
    REGISTRY.with_borrow_mut(|registry| {
        let registry = registry
            .as_mut()
            .ok_or_else(|| io::Error::other("Carbon shortcut handler unavailable"))?;
        let id = shortcut.id();
        if enabled {
            if registry.hotkeys.contains_key(&id) {
                return Ok(());
            }
            let mut reference = null_mut();
            // SAFETY: This registry can only be reached on its owning thread.
            carbon_result("RegisterEventHotKey", unsafe {
                RegisterEventHotKey(
                    code,
                    carbon_modifiers(shortcut.mods),
                    HotkeyId {
                        signature: SIGNATURE,
                        id,
                    },
                    GetApplicationEventTarget(),
                    EXCLUSIVE,
                    &mut reference,
                )
            })?;
            let reference = NonNull::new(reference)
                .ok_or_else(|| io::Error::other("Missing Carbon shortcut handle"))?;
            registry.hotkeys.insert(id, (shortcut, reference));
        } else if let Some((_, reference)) = registry.hotkeys.get(&id) {
            // SAFETY: The handle belongs to a successful registration above.
            carbon_result("UnregisterEventHotKey", unsafe {
                UnregisterEventHotKey(reference.as_ptr())
            })?;
            registry.hotkeys.remove(&id);
        }
        Ok(())
    })
}

unsafe extern "C" fn handle_carbon_event(_: EventRef, event: EventRef, _: EventRef) -> i32 {
    let mut hotkey = HotkeyId {
        signature: 0,
        id: 0,
    };
    // SAFETY: Carbon provides a live event, and the buffer matches typeEventHotKeyID.
    if unsafe {
        GetEventParameter(
            event,
            DIRECT_OBJECT,
            HOTKEY_ID_TYPE,
            null_mut(),
            size_of::<HotkeyId>(),
            null_mut(),
            (&mut hotkey as *mut HotkeyId).cast(),
        )
    } != 0
        || hotkey.signature != SIGNATURE
    {
        return NOT_HANDLED;
    }
    let target = REGISTRY.with(|registry| {
        let registry = registry.try_borrow().ok()?;
        let registry = registry.as_ref()?;
        let (shortcut, _) = registry.hotkeys.get(&hotkey.id)?;
        Some((registry.app.clone(), *shortcut))
    });
    if let Some((app, shortcut)) = target {
        // SAFETY: The same live event is valid throughout this callback.
        let state = match unsafe { GetEventKind(event) } {
            KEY_PRESSED => ShortcutState::Pressed,
            KEY_RELEASED => ShortcutState::Released,
            _ => return NOT_HANDLED,
        };
        super::handle_event(&app, shortcut, state);
    }
    0
}

fn carbon_result(operation: &str, status: i32) -> io::Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{operation}: Carbon error {status}"
        )))
    }
}

fn carbon_modifiers(modifiers: Modifiers) -> u32 {
    let mut mask = 0;
    for (flag, bit) in [
        (Modifiers::SUPER | Modifiers::META, 8),
        (Modifiers::SHIFT, 9),
        (Modifiers::ALT, 11),
        (Modifiers::CONTROL, 12),
    ] {
        if modifiers.intersects(flag) {
            mask |= 1 << bit;
        }
    }
    mask
}

// Virtual key codes from HIToolbox/Events.h. Keep physical positions to match
// KeyboardEvent.code and the existing shortcut format across layouts.
pub fn key_code(code: Code) -> Option<u32> {
    use Code::*;
    let key = match code {
        KeyA => 0x00,
        KeyB => 0x0b,
        KeyC => 0x08,
        KeyD => 0x02,
        KeyE => 0x0e,
        KeyF => 0x03,
        KeyG => 0x05,
        KeyH => 0x04,
        KeyI => 0x22,
        KeyJ => 0x26,
        KeyK => 0x28,
        KeyL => 0x25,
        KeyM => 0x2e,
        KeyN => 0x2d,
        KeyO => 0x1f,
        KeyP => 0x23,
        KeyQ => 0x0c,
        KeyR => 0x0f,
        KeyS => 0x01,
        KeyT => 0x11,
        KeyU => 0x20,
        KeyV => 0x09,
        KeyW => 0x0d,
        KeyX => 0x07,
        KeyY => 0x10,
        KeyZ => 0x06,
        Digit0 => 0x1d,
        Digit1 => 0x12,
        Digit2 => 0x13,
        Digit3 => 0x14,
        Digit4 => 0x15,
        Digit5 => 0x17,
        Digit6 => 0x16,
        Digit7 => 0x1a,
        Digit8 => 0x1c,
        Digit9 => 0x19,
        F1 => 0x7a,
        F2 => 0x78,
        F3 => 0x63,
        F4 => 0x76,
        F5 => 0x60,
        F6 => 0x61,
        F7 => 0x62,
        F8 => 0x64,
        F9 => 0x65,
        F10 => 0x6d,
        F11 => 0x67,
        F12 => 0x6f,
        F13 => 0x69,
        F14 => 0x6b,
        F15 => 0x71,
        F16 => 0x6a,
        F17 => 0x40,
        F18 => 0x4f,
        F19 => 0x50,
        F20 => 0x5a,
        Numpad0 => 0x52,
        Numpad1 => 0x53,
        Numpad2 => 0x54,
        Numpad3 => 0x55,
        Numpad4 => 0x56,
        Numpad5 => 0x57,
        Numpad6 => 0x58,
        Numpad7 => 0x59,
        Numpad8 => 0x5b,
        Numpad9 => 0x5c,
        NumpadDecimal => 0x41,
        NumpadMultiply => 0x43,
        NumpadAdd => 0x45,
        NumpadDivide => 0x4b,
        NumpadEnter => 0x4c,
        NumpadSubtract => 0x4e,
        NumpadEqual => 0x51,
        Equal => 0x18,
        Minus => 0x1b,
        BracketRight => 0x1e,
        BracketLeft => 0x21,
        Quote => 0x27,
        Semicolon => 0x29,
        Backslash => 0x2a,
        Comma => 0x2b,
        Slash => 0x2c,
        Period => 0x2f,
        Backquote => 0x32,
        Enter => 0x24,
        Tab => 0x30,
        Space => 0x31,
        Backspace => 0x33,
        Escape => 0x35,
        CapsLock => 0x39,
        PrintScreen => 0x46,
        NumLock => 0x47,
        AudioVolumeUp => 0x48,
        AudioVolumeDown => 0x49,
        AudioVolumeMute => 0x4a,
        Insert => 0x72,
        Home => 0x73,
        PageUp => 0x74,
        Delete => 0x75,
        End => 0x77,
        PageDown => 0x79,
        ArrowLeft => 0x7b,
        ArrowRight => 0x7c,
        ArrowDown => 0x7d,
        ArrowUp => 0x7e,
        _ => return None,
    };
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carbon_codes_and_modifier_masks_match_physical_shortcuts() {
        assert_eq!(key_code(Code::KeyE), Some(0x0e));
        assert_eq!(key_code(Code::F9), Some(0x65));
        assert_eq!(key_code(Code::ArrowUp), Some(0x7e));
        assert_eq!(key_code(Code::MediaPlayPause), None);
        let combo: Shortcut = "CommandOrControl+Control+Alt+Shift+E".parse().unwrap();
        assert_eq!(carbon_modifiers(combo.mods), 0x1b00);
    }
}
