//! Eyelid: turns the screen off after a period without input,
//! while the system, services and apps keep running.
//!
//! Core rules:
//! - Mode ON:  no input for `timeout` (default 5 min) -> screen off.
//!             Any input (mouse, touchpad, keyboard) wakes the screen
//!             and restarts the idle timer.
//! - Mode OFF: Eyelid does nothing; Windows behaves normally.
//! - Toggle with Ctrl+Alt+L, tray icon left-click, or tray menu.
//! - Starts in Mode ON.
//!
//! Optional (off by default, needs admin): "Skip password on wake".
//! - While Eyelid is ON, the Windows setting "Require a password on wakeup"
//!   is set to 0. When Eyelid is OFF or exits, the ORIGINAL values are restored.
//! - Enabling it registers one scheduled task ("Eyelid") so Eyelid starts
//!   elevated at logon without a UAC prompt. Disabling it removes the task.

#![windows_subsystem = "windows"]

use std::cell::Cell;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Output;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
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
const ID_NOLOCK: usize = 1003;
const ID_AWAKE: usize = 1004;
const ID_UNINSTALL: usize = 1005;
const SC_MONITORPOWER_CMD: usize = 0xF170;
const MONITOR_OFF: isize = 2;
const REASSERT_MS: u32 = 30_000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TASK_NAME: &str = "Eyelid";

static ENABLED: AtomicBool = AtomicBool::new(true);
static NOLOCK_PREF: AtomicBool = AtomicBool::new(false);
static KEEP_AWAKE: AtomicBool = AtomicBool::new(true);
static SENT: AtomicBool = AtomicBool::new(false);
static LAST_SENT: AtomicU32 = AtomicU32::new(0);
static TIMEOUT_MS: AtomicU32 = AtomicU32::new(300_000);

thread_local! {
    static ICONS: Cell<Option<(HICON, HICON)>> = const { Cell::new(None) };
    static TASKBAR_MSG: Cell<u32> = const { Cell::new(0) };
}

// ---------------------------------------------------------------- helpers

fn run(cmd: &str, args: &[&str]) -> Option<Output> {
    std::process::Command::new(cmd)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
}

fn is_admin() -> bool {
    unsafe { IsUserAnAdmin().as_bool() }
}

// ------------------------------------------------- password-on-wake logic

fn state_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("Eyelid").join("restore.txt"))
}

fn save_state(ac: u32, dc: u32) {
    if let Some(p) = state_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, format!("{ac} {dc}"));
    }
}

fn load_state() -> Option<(u32, u32)> {
    let s = std::fs::read_to_string(state_path()?).ok()?;
    let mut it = s.split_whitespace();
    let ac = it.next()?.parse().ok()?;
    let dc = it.next()?.parse().ok()?;
    Some((ac, dc))
}

/// Reads the current AC/DC value of "Require a password on wakeup".
/// The setting is hidden, so `/qh` is needed. The last two hex numbers in the
/// output are AC then DC; this does not depend on the Windows language.
fn read_prompt() -> Option<(u32, u32)> {
    let out = run("powercfg", &["/qh", "scheme_current", "sub_none", "consolelock"])?;
    let text = String::from_utf8_lossy(&out.stdout);
    let vals: Vec<u32> = text
        .lines()
        .filter_map(|l| {
            let t = l.split_whitespace().last()?;
            u32::from_str_radix(t.strip_prefix("0x")?, 16).ok()
        })
        .collect();
    if vals.len() < 2 {
        return None;
    }
    let (ac, dc) = (vals[vals.len() - 2], vals[vals.len() - 1]);
    // Valid values are only 0 or 1. Anything else means we misread the output.
    if ac > 1 || dc > 1 {
        return None;
    }
    Some((ac, dc))
}

fn write_prompt(ac: u32, dc: u32) {
    let _ = run(
        "powercfg",
        &["/setacvalueindex", "scheme_current", "sub_none", "consolelock", &ac.to_string()],
    );
    let _ = run(
        "powercfg",
        &["/setdcvalueindex", "scheme_current", "sub_none", "consolelock", &dc.to_string()],
    );
    let _ = run("powercfg", &["/setactive", "scheme_current"]);
}

/// on = true : remember original values (once), then set both to 0.
/// on = false: put the remembered original values back.
fn prompt_apply(on: bool) {
    if on {
        if load_state().is_none() {
            match read_prompt() {
                Some((ac, dc)) => save_state(ac, dc),
                None => return, // could not read the original: change nothing
            }
        }
        write_prompt(0, 0);
    } else if let Some((ac, dc)) = load_state() {
        write_prompt(ac, dc);
        if let Some(p) = state_path() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Applies the right state for "Eyelid ON/OFF" when the feature is opted in.
fn sync_prompt() {
    if NOLOCK_PREF.load(Ordering::Relaxed) {
        prompt_apply(ENABLED.load(Ordering::Relaxed));
    }
}

// --------------------------------------------------- scheduled task logic

fn task_exists() -> bool {
    run("schtasks", &["/query", "/tn", TASK_NAME])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn create_task() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let exe = exe.to_string_lossy().replace('\'', "''");
    // Battery settings are set explicitly: by default a task is stopped on battery.
    let script = format!(
        "$u=[Security.Principal.WindowsIdentity]::GetCurrent().Name; \
         $a=New-ScheduledTaskAction -Execute '{exe}' -Argument '--nolock'; \
         $t=New-ScheduledTaskTrigger -AtLogOn -User $u; \
         $s=New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero); \
         $p=New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive -RunLevel Highest; \
         Register-ScheduledTask -TaskName {TASK_NAME} -Action $a -Trigger $t -Settings $s -Principal $p -Force | Out-Null"
    );
    run("powershell", &["-NoProfile", "-NonInteractive", "-Command", &script])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn delete_task() {
    let _ = run("schtasks", &["/delete", "/tn", TASK_NAME, "/f"]);
}

/// Asks Windows (UAC) to start this exe again as admin with the given argument.
fn relaunch_elevated(arg: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut path: Vec<u16> = exe.as_os_str().encode_wide().collect();
    path.push(0);
    let mut params: Vec<u16> = arg.encode_utf16().collect();
    params.push(0);
    unsafe {
        let r = ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(path.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        (r.0 as usize) > 32
    }
}

fn enable_nolock() {
    NOLOCK_PREF.store(true, Ordering::Relaxed);
    if !create_task() {
        unsafe {
            MessageBoxW(
                None,
                w!("Could not register the startup task. \"Skip password on wake\" works until you exit Eyelid, but will not start automatically after a reboot."),
                w!("Eyelid"),
                MB_OK | MB_ICONWARNING,
            );
        }
    }
    sync_prompt();
}

unsafe fn toggle_nolock(hwnd: HWND) {
    if NOLOCK_PREF.load(Ordering::Relaxed) {
        // Turn the feature off: restore the original setting, remove the task.
        NOLOCK_PREF.store(false, Ordering::Relaxed);
        prompt_apply(false);
        delete_task();
        tray(hwnd, NIM_MODIFY);
    } else if is_admin() {
        enable_nolock();
        tray(hwnd, NIM_MODIFY);
    } else if relaunch_elevated("--enable-nolock") {
        // The elevated copy takes over; this one closes.
        let _ = DestroyWindow(hwnd);
    }
}

// ------------------------------------------------------------- keep awake

/// While Eyelid is ON (and the option is checked) Windows is told the system is
/// in use, so it does not go to sleep because of inactivity. Must run on the
/// main thread. Closing the lid or pressing the power button still sleeps.
fn sync_awake() {
    let on = ENABLED.load(Ordering::Relaxed) && KEEP_AWAKE.load(Ordering::Relaxed);
    unsafe {
        SetThreadExecutionState(if on {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED
        } else {
            ES_CONTINUOUS
        });
    }
}

fn toggle_awake() {
    let now = !KEEP_AWAKE.load(Ordering::Relaxed);
    KEEP_AWAKE.store(now, Ordering::Relaxed);
    sync_awake();
}

// --------------------------------------------------------------- uninstall

fn remove_startup_shortcuts() {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(a) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\Startup"));
    }
    if let Some(a) = std::env::var_os("ProgramData") {
        dirs.push(PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\StartUp"));
    }
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.contains("eyelid") && n.ends_with(".lnk") {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
}

/// Removes everything Eyelid ever changed, then deletes the exe itself.
fn uninstall() {
    NOLOCK_PREF.store(false, Ordering::Relaxed);
    let exe = std::env::current_exe().ok();
    // Stop any other running copy (for example an elevated one).
    if let Some(name) = exe.as_ref().and_then(|e| e.file_name()) {
        let pid = std::process::id();
        let _ = run(
            "taskkill",
            &["/F", "/IM", &name.to_string_lossy(), "/FI", &format!("PID ne {pid}")],
        );
    }
    prompt_apply(false); // restore the original password-on-wake setting
    delete_task();
    remove_startup_shortcuts();
    if let Some(p) = state_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    // A running exe cannot delete itself: a short-lived helper does it after we exit.
    if let Some(e) = exe {
        let _ = std::process::Command::new("cmd")
            .raw_arg(format!(
                "/c ping 127.0.0.1 -n 4 >nul & del /f /q \"{}\"",
                e.display()
            ))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

unsafe fn uninstall_flow(hwnd: HWND) {
    let r = MessageBoxW(
        None,
        w!("Remove Eyelid completely?\n\nThis restores your password-on-wake setting, removes the startup task and shortcuts, and deletes eyelid.exe."),
        w!("Eyelid"),
        MB_YESNO | MB_ICONQUESTION,
    );
    if r != IDYES {
        return;
    }
    if is_admin() || !task_exists() {
        uninstall();
        MessageBoxW(None, w!("Eyelid was removed."), w!("Eyelid"), MB_OK);
        let _ = DestroyWindow(hwnd);
    } else if relaunch_elevated("--uninstall") {
        // The elevated copy does the removal and shows the final message.
        let _ = DestroyWindow(hwnd);
    }
}

// --------------------------------------------------------- screen-off logic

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

// ------------------------------------------------------------------- tray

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
    if !ENABLED.load(Ordering::Relaxed) {
        return "Eyelid: OFF (screen behaves normally)".to_string();
    }
    let s = TIMEOUT_MS.load(Ordering::Relaxed) / 1000;
    let t = if s % 60 == 0 {
        format!("{} min", s / 60)
    } else {
        format!("{} s", s)
    };
    if NOLOCK_PREF.load(Ordering::Relaxed) {
        format!("Eyelid: ON ({t} idle, no password on wake)")
    } else {
        format!("Eyelid: ON (screen off after {t} idle)")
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
    sync_prompt();
    sync_awake();
    tray(hwnd, NIM_MODIFY);
}

unsafe fn show_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else { return };
    let label = if ENABLED.load(Ordering::Relaxed) {
        w!("Disable (keep screen on)")
    } else {
        w!("Enable auto screen-off")
    };
    let nolock_flags = if NOLOCK_PREF.load(Ordering::Relaxed) {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    let awake_flags = if KEEP_AWAKE.load(Ordering::Relaxed) {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    let _ = AppendMenuW(menu, MF_STRING, ID_TOGGLE, label);
    let _ = AppendMenuW(menu, awake_flags, ID_AWAKE, w!("Keep system awake (no sleep)"));
    let _ = AppendMenuW(menu, nolock_flags, ID_NOLOCK, w!("Skip password on wake (admin)"));
    let _ = AppendMenuW(menu, MF_STRING, ID_UNINSTALL, w!("Uninstall Eyelid..."));
    let _ = AppendMenuW(menu, MF_STRING, ID_EXIT, w!("Exit"));
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, Some(0), hwnd, None);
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
                ID_NOLOCK => toggle_nolock(hwnd),
                ID_AWAKE => toggle_awake(),
                ID_UNINSTALL => uninstall_flow(hwnd),
                ID_EXIT => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_ENDSESSION => {
            // Windows is shutting down / logging off: put the setting back.
            if wp.0 != 0 && NOLOCK_PREF.load(Ordering::Relaxed) {
                prompt_apply(false);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            if NOLOCK_PREF.load(Ordering::Relaxed) {
                prompt_apply(false);
            }
            tray(hwnd, NIM_DELETE);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ------------------------------------------------------------------- main

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let nolock_arg = has("--nolock"); // started by the scheduled task
    let enable_arg = has("--enable-nolock"); // started by the tray menu via UAC

    // Optional: eyelid.exe --timeout 120   (seconds, 5..86400)
    if let Some(i) = args.iter().position(|a| a == "--timeout") {
        if let Some(s) = args.get(i + 1).and_then(|v| v.parse::<u32>().ok()) {
            TIMEOUT_MS.store(s.clamp(5, 86_400) * 1000, Ordering::Relaxed);
        }
    }

    // Elevated helper started by the tray menu: remove everything and quit.
    if has("--uninstall") {
        uninstall();
        unsafe {
            MessageBoxW(None, w!("Eyelid was removed."), w!("Eyelid"), MB_OK);
        }
        return;
    }

    let admin = is_admin();

    // The feature is on and a plain (non-admin) copy was started, e.g. from a
    // Startup shortcut: hand over to the elevated task (no UAC prompt) and quit.
    if !admin && !nolock_arg && !enable_arg && task_exists() {
        let _ = run("schtasks", &["/run", "/tn", TASK_NAME]);
        return;
    }

    unsafe {
        // Single instance. After a UAC relaunch the old copy needs a moment to exit.
        let tries = if enable_arg { 20 } else { 1 };
        let mut guard: Option<HANDLE> = None;
        for _ in 0..tries {
            if let Ok(h) = CreateMutexW(None, true, w!("Local\\Eyelid.SingleInstance")) {
                if GetLastError() != ERROR_ALREADY_EXISTS {
                    guard = Some(h);
                    break;
                }
                let _ = CloseHandle(h);
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        if guard.is_none() {
            return;
        }

        if admin {
            // Put back anything a previous crashed run left behind.
            prompt_apply(false);
            if enable_arg {
                enable_nolock();
            } else if nolock_arg {
                NOLOCK_PREF.store(true, Ordering::Relaxed);
                sync_prompt();
            }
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
        sync_awake();

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
