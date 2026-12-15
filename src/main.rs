//! Eyelid: turns the screen off after a period without input,
//! while the system, services and apps keep running.
//!
//! Rules:
//! - Mode ON:  no input for `timeout` (default 5 min) -> screen off.
//!             Any input (mouse, touchpad, keyboard) wakes the screen
//!             and restarts the idle timer.
//! - Mode OFF: Eyelid does nothing; Windows behaves normally.
//! - Toggle with Ctrl+Alt+L, tray icon left-click, or tray menu.
//! - Starts in Mode ON.

#![windows_subsystem = "windows"]

use std::cell::Cell;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
const TIMER_ID: usize = 1;
const HOTKEY_ID: i32 = 1;
const ID_TOGGLE: usize = 1001;
const ID_EXIT: usize = 1002;
const SC_MONITORPOWER_CMD: usize = 0xF170;
const MONITOR_OFF: isize = 2;
const REASSERT_MS: u32 = 30_000;

static ENABLED: AtomicBool = AtomicBool::new(true);
static SENT: AtomicBool = AtomicBool::new(false);
static LAST_SENT: AtomicU32 = AtomicU32::new(0);
static TIMEOUT_MS: AtomicU32 = AtomicU32::new(300_000);

thread_local! {
    static ICONS: Cell<Option<(HICON, HICON)>> = const { Cell::new(None) };
    static TASKBAR_MSG: Cell<u32> = const { Cell::new(0) };
}

/// Milliseconds since the last keyboard/mouse/touchpad input.
fn idle_ms() -> u32 {
    let mut lii = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if GetLastInputInfo(&mut lii).as_bool() {
            GetTickCount().wrapping_sub(lii.dwTime)
        } else {
            0
        }
    }
}

/// Runs once per second.
fn tick() {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let idle = idle_ms();
    if idle < TIMEOUT_MS.load(Ordering::Relaxed) {
        SENT.store(false, Ordering::Relaxed);
        return;
    }
    let now = unsafe { GetTickCount() };
    let due = !SENT.load(Ordering::Relaxed)
        || now.wrapping_sub(LAST_SENT.load(Ordering::Relaxed)) >= REASSERT_MS;
    if due {
        // Re-sent every 30 s while idle, in case a notification woke the screen.
        unsafe {
            let _ = PostMessageW(
                Some(HWND_BROADCAST),
                WM_SYSCOMMAND,
                WPARAM(SC_MONITORPOWER_CMD),
                LPARAM(MONITOR_OFF),
            );
        }
        SENT.store(true, Ordering::Relaxed);
        LAST_SENT.store(now, Ordering::Relaxed);
    }
}

/// Draws a 16x16 filled circle as a tray icon.
fn make_icon(r: u8, g: u8, b: u8) -> HICON {
    const N: usize = 16;
    let mut xor = [0u8; N * N * 4];
    let mut and = [0xFFu8; N * 2];
    for y in 0..N {
        for x in 0..N {
            let dx = x as f32 + 0.5 - 8.0;
            let dy = y as f32 + 0.5 - 8.0;
            if dx * dx + dy * dy <= 49.0 {
                let i = (y * N + x) * 4;
                xor[i] = b;
                xor[i + 1] = g;
                xor[i + 2] = r;
                xor[i + 3] = 255;
                and[y * 2 + x / 8] &= !(0x80u8 >> (x % 8));
            }
        }
    }
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        CreateIcon(Some(hinst), N as i32, N as i32, 1, 32, and.as_ptr(), xor.as_ptr())
            .unwrap_or_default()
    }
}

fn tip_text() -> String {
    if ENABLED.load(Ordering::Relaxed) {
        let s = TIMEOUT_MS.load(Ordering::Relaxed) / 1000;
        if s % 60 == 0 {
            format!("Eyelid: ON (screen off after {} min idle)", s / 60)
        } else {
            format!("Eyelid: ON (screen off after {} s idle)", s)
        }
    } else {
        "Eyelid: OFF (screen behaves normally)".to_string()
    }
}

unsafe fn tray(hwnd: HWND, action: NOTIFY_ICON_MESSAGE) {
    let (on, off) = ICONS.with(|c| c.get()).unwrap_or_default();
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = if ENABLED.load(Ordering::Relaxed) { on } else { off };
    let tip: Vec<u16> = tip_text().encode_utf16().collect();
    let n = tip.len().min(nid.szTip.len() - 1);
    nid.szTip[..n].copy_from_slice(&tip[..n]);
    let _ = Shell_NotifyIconW(action, &nid);
}

unsafe fn toggle(hwnd: HWND) {
    let now = !ENABLED.load(Ordering::Relaxed);
    ENABLED.store(now, Ordering::Relaxed);
    SENT.store(false, Ordering::Relaxed);
    tray(hwnd, NIM_MODIFY);
}

unsafe fn show_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else { return };
    let label = if ENABLED.load(Ordering::Relaxed) {
        w!("Disable (keep screen on)")
    } else {
        w!("Enable auto screen-off")
    };
    let _ = AppendMenuW(menu, MF_STRING, ID_TOGGLE, label);
    let _ = AppendMenuW(menu, MF_STRING, ID_EXIT, w!("Exit"));
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None);
    let _ = DestroyMenu(menu);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Explorer restarted: tray icon must be added again.
    if msg == TASKBAR_MSG.with(|c| c.get()) && msg != 0 {
        tray(hwnd, NIM_ADD);
        return LRESULT(0);
    }
    match msg {
        WM_TIMER => {
            tick();
            LRESULT(0)
        }
        WM_HOTKEY => {
            toggle(hwnd);
            LRESULT(0)
        }
        WM_TRAY => {
            match (lp.0 as u32) & 0xFFFF {
                WM_LBUTTONUP => toggle(hwnd),
                WM_RBUTTONUP => show_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wp.0 & 0xFFFF {
                ID_TOGGLE => toggle(hwnd),
                ID_EXIT => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            tray(hwnd, NIM_DELETE);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn main() {
    // Optional: eyelid.exe --timeout 120   (seconds, 5..86400)
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--timeout") {
        if let Some(s) = args.get(i + 1).and_then(|v| v.parse::<u32>().ok()) {
            TIMEOUT_MS.store(s.clamp(5, 86_400) * 1000, Ordering::Relaxed);
        }
    }

    unsafe {
        // Single instance.
        let _mutex = CreateMutexW(None, true, w!("Local\\Eyelid.SingleInstance"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }

        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class = w!("EyelidHiddenWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);

        TASKBAR_MSG.with(|c| c.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
        ICONS.with(|c| c.set(Some((make_icon(46, 160, 67), make_icon(130, 130, 130)))));

        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Eyelid"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst),
            None,
        ) else {
            return;
        };

        // Ctrl+Alt+L. If another app owns it, the tray icon still works.
        let _ = RegisterHotKey(
            Some(hwnd),
            HOTKEY_ID,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            'L' as u32,
        );
        SetTimer(Some(hwnd), TIMER_ID, 1000, None);
        tray(hwnd, NIM_ADD);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
