// capswap — background utility without a window or tray icon (Windows only).
//
//   Caps Lock            -> switch keyboard layout (simulated Win+Space)
//   Shift + Caps Lock    -> classic Caps Lock (case toggle)
//
// Usage:  capswap.exe
// Autostart (the user-level equivalent of a "service"):
//   capswap.exe install    — add to HKCU\...\Run
//   capswap.exe uninstall  — remove from autostart
//
// Note: a real Windows service (Session 0) cannot intercept user input, so the
// tool runs in the interactive session. Layout switching is done via the
// Win+Space system shortcut — the only reliable way to change another window's
// layout from another process (AttachThreadInput+ActivateKeyboardLayout does
// not work on modern Windows; verified experimentally). The Windows language
// overlay is NOT shown for a short press (it only appears when Win is held
// for about a second).

#![windows_subsystem = "windows"]

use std::cell::Cell;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, GetAsyncKeyState, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    VK_CAPITAL, VK_LWIN, VK_SHIFT, VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, SetWindowsHookExW,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

// Scan codes for keybd_event.
const SCAN_LWIN: u8 = 0xDB;
const SCAN_SPACE: u8 = 0x39;

// Flag "we are currently synthesizing Caps Lock for Shift+Caps Lock":
// such injected events are passed through, foreign injected ones are handled.
thread_local! {
    static SYNTHESIZING: Cell<bool> = const { Cell::new(false) };
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("install") => cmd_install(),
        Some("uninstall") => cmd_uninstall(),
        Some("help") | Some("-?") | Some("--help") => cmd_help(),
        _ => cmd_run(),
    }
}

// ---------------------------------------------------------------- run mode

fn cmd_run() {
    // Single instance only.
    unsafe {
        let name: Vec<u16> = "CapSwapMutex".encode_utf16().chain([0]).collect();
        let _h = CreateMutexW(None, false, PCWSTR::from_raw(name.as_ptr()));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return; // already running
        }
    }

    unsafe {
        let hmod = GetModuleHandleW(None).unwrap_or_default();
        if SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_ll_proc), hmod, 0).is_err() {
            return;
        }
        // A low-level hook needs a continuous message loop.
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {}
    }
}

unsafe extern "system" fn keyboard_ll_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let kbd = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // Our own synthesized Caps Lock presses (for Shift+Caps Lock) are
        // passed through, otherwise the caps state would never toggle.
        let injected = kbd.flags & LLKHF_INJECTED == LLKHF_INJECTED;
        let mine = injected && SYNTHESIZING.with(|s| s.get());
        if kbd.vkCode == VK_CAPITAL.0 as u32 && !mine {
            let is_down = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
            if is_down {
                let shift = GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000 != 0;
                if shift {
                    // Old-style caps lock: toggle case.
                    SYNTHESIZING.with(|s| s.set(true));
                    keybd_event(VK_CAPITAL.0 as u8, kbd.scanCode as u8, KEYEVENTF_EXTENDEDKEY, 0);
                    keybd_event(
                        VK_CAPITAL.0 as u8,
                        kbd.scanCode as u8,
                        KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                        0,
                    );
                    SYNTHESIZING.with(|s| s.set(false));
                } else {
                    switch_layout();
                }
            }
            // Swallow both the press and the release of Caps Lock.
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Switch the active window's layout via the Win+Space system shortcut.
fn switch_layout() {
    unsafe {
        keybd_event(VK_LWIN.0 as u8, SCAN_LWIN, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(VK_SPACE.0 as u8, SCAN_SPACE, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(VK_SPACE.0 as u8, SCAN_SPACE, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_LWIN.0 as u8, SCAN_LWIN, KEYEVENTF_KEYUP, 0);
    }
}

// ------------------------------------------------------- install/uninstall

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "CapSwap";

fn cmd_install() {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(_) => return,
    };
    let value = format!("\"{}\"", exe.display());
    let ok = reg(&[
        "add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &value, "/f",
    ]);
    if ok {
        println!("Installed to autostart: {value}");
    } else {
        println!("Failed to write to the registry.");
    }
}

fn cmd_uninstall() {
    let ok = reg(&["delete", RUN_KEY, "/v", RUN_VALUE, "/f"]);
    if ok {
        println!("Removed from autostart.");
    } else {
        println!("Not found in autostart (or an error occurred).");
    }
}

fn cmd_help() {
    println!(
        "capswap — Caps Lock switches the layout, Shift+Caps Lock toggles case.\n\
         \n\
         Run:       capswap.exe\n\
         install:   capswap.exe install   — start at logon\n\
         uninstall: capswap.exe uninstall\n\
         \n\
         Layout switching simulates Win+Space (a system shortcut);\n\
         the layouts installed in Windows are used."
    );
}

fn reg(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}