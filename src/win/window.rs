//! Window enumeration & manipulation, mirroring the Python
//! `getListWindows`, `setSize`, `setAlwaysOnTop`, `setTop`, `setHide`,
//! `setShow`, `setMinimize`, `setMaximize`, `setRestore` methods.

use crate::error::{DcmdError, Result};
use crate::types::WindowInfo;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetSystemMetrics, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, MoveWindow, SetWindowPos,
    ShowWindow, HWND_NOTOPMOST, HWND_TOPMOST, SET_WINDOW_POS_FLAGS,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE,
    SW_RESTORE, SW_SHOW,
};

/// Window titles the original tool always excludes from listings — mostly
/// invisible helper/IME/tray windows that clutter output.
pub const EXCLUDED_TITLES: &[&str] = &[
    "Form1",
    "Default IME",
    "MSCTFIME UI",
    "frmTray",
    "frmBar",
    "frmLine1",
    "frmLine2",
    "frmLine3",
    "frmLine4",
    "frmLine5",
    "Rating",
    "CD Art Display 1.x Class",
    "CADnotifier",
    "CiceroUIWndFrame",
    "VistaSwitcher",
    "DDE Server Window",
    "uninteresting",
    "DWM Notification Window",
    "EndSessionWindow",
    "Program Manager",
    "GetPosWnd",
    "igfxtrayWindow",
];

pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

pub fn window_rect(hwnd: HWND) -> Result<RECT> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }
        .map_err(|_| DcmdError::Win32Call("GetWindowRect", last_error()))?;
    Ok(rect)
}

fn window_title(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len == 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..copied as usize])
}

struct EnumCtx {
    include_all: bool,
    windows: Vec<WindowInfo>,
    /// Pre-populated process table, used to fill in a title when a window
    /// has no text (mirrors the Python fallback to `psutil.Process(pid).name()`).
    procs: sysinfo::System,
}

extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = unsafe { &mut *(lparam.0 as *mut EnumCtx) };

    let mut title = window_title(hwnd);
    let rect = match window_rect(hwnd) {
        Ok(r) => r,
        Err(_) => RECT::default(),
    };

    let mut pid: u32 = 0;
    let tid = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32)) };

    if title.is_empty() {
        if let Some(p) = ctx.procs.process(sysinfo::Pid::from_u32(pid)) {
            title = p.name().to_string_lossy().to_string();
        }
    }

    let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
    let excluded = EXCLUDED_TITLES.contains(&title.as_str()) || title.chars().count() == 1;

    if ctx.include_all || !excluded {
        if !title.is_empty() || ctx.include_all {
            ctx.windows.push(WindowInfo {
                title,
                rect: (rect.left, rect.top, rect.right, rect.bottom),
                pid,
                tid,
                hwnd: hwnd.0 as isize,
                visible,
            });
        }
    }

    BOOL::from(true)
}

/// Mirrors `getListWindows(all=...)` minus the interactive filtering
/// (handled at a higher level in `manager.rs`).
pub fn enum_windows(include_all: bool) -> Vec<WindowInfo> {
    let procs = sysinfo::System::new_all();
    let mut ctx = EnumCtx {
        include_all,
        windows: Vec::new(),
        procs,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.windows
}

/// Mirrors `setSize()` / `MoveWindow`.
pub fn move_window(hwnd: HWND, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
    unsafe { MoveWindow(hwnd, x, y, width, height, true) }
        .map_err(|_| DcmdError::Win32Call("MoveWindow", last_error()))
}

/// Mirrors `setAlwaysOnTop()` / `setNormal()`. Not currently wired to a CLI
/// flag (the current CLI always preserves position via
/// `set_topmost_inplace`); kept for API parity and potential library use.
#[allow(dead_code)]
pub fn set_topmost(hwnd: HWND, topmost: bool, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
    let insert_after = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe { SetWindowPos(hwnd, insert_after, x, y, width, height, SET_WINDOW_POS_FLAGS(0)) }
        .map_err(|_| DcmdError::Win32Call("SetWindowPos", last_error()))
}

/// Changes only the z-order (topmost vs. not) of `hwnd`, leaving its
/// position and size untouched. Used by `setTop()`.
///
/// Note: this must **not** pass `SWP_NOZORDER` — that flag tells Windows to
/// *ignore* `hwndInsertAfter`, which would silently defeat the entire
/// purpose of this call. `SWP_NOMOVE | SWP_NOSIZE` is the correct pair for
/// "change z-order only".
pub fn set_topmost_inplace(hwnd: HWND, topmost: bool) -> Result<()> {
    let insert_after = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe { SetWindowPos(hwnd, insert_after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }
        .map_err(|_| DcmdError::Win32Call("SetWindowPos", last_error()))
}

pub fn show(hwnd: HWND) {
    let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
}

pub fn hide(hwnd: HWND) {
    let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
}

pub fn minimize(hwnd: HWND) {
    let _ = unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
}

pub fn maximize(hwnd: HWND) {
    let _ = unsafe { ShowWindow(hwnd, SW_MAXIMIZE) };
    bring_to_top(hwnd);
}

pub fn restore(hwnd: HWND) {
    let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    bring_to_top(hwnd);
}

pub fn bring_to_top(hwnd: HWND) {
    let _ = unsafe { BringWindowToTop(hwnd) };
}

/// Helper to reconstruct an `HWND` from the isize we stash in
/// `WindowInfo::hwnd`.
pub fn hwnd_of(raw: isize) -> HWND {
    HWND(raw as _)
}

fn last_error() -> u32 {
    unsafe { windows::Win32::Foundation::GetLastError().0 }
}
