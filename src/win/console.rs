//! Direct bindings around the Win32 console APIs used by the original
//! Python `dcmd` class: `GetStdHandle`, `GetConsoleScreenBufferInfo`,
//! `SetConsoleScreenBufferSize`, `SetConsoleWindowInfo` and
//! `SetCurrentConsoleFontEx`.

use crate::error::{DcmdError, Result};
use crate::types::BufferInfo;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Console::{
    GetConsoleScreenBufferInfo, GetStdHandle, SetConsoleScreenBufferSize,
    SetConsoleWindowInfo, SetCurrentConsoleFontEx, CONSOLE_FONT_INFOEX,
    CONSOLE_SCREEN_BUFFER_INFO, COORD, SMALL_RECT, STD_OUTPUT_HANDLE,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

/// Wraps the process's STDOUT console handle, matching `self.hdl` in the
/// Python class.
pub struct Console {
    handle: windows::Win32::Foundation::HANDLE,
}

impl Console {
    pub fn new() -> Result<Self> {
        let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }
            .map_err(|_| DcmdError::Win32Call("GetStdHandle", last_error()))?;
        Ok(Self { handle })
    }

    /// Foreground window handle at process start, equivalent to the
    /// module-level `HANDLE = win32gui.GetForegroundWindow()`.
    pub fn foreground_window() -> HWND {
        unsafe { GetForegroundWindow() }
    }

    /// Mirrors `getBuffer()`.
    pub fn buffer_info(&self) -> Result<BufferInfo> {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        unsafe { GetConsoleScreenBufferInfo(self.handle, &mut info) }
            .map_err(|_| DcmdError::Win32Call("GetConsoleScreenBufferInfo", last_error()))?;
        Ok(BufferInfo {
            width: info.dwSize.X,
            height: info.dwSize.Y,
            cursor_x: info.dwCursorPosition.X,
            cursor_y: info.dwCursorPosition.Y,
            attributes: info.wAttributes.0,
            left: info.srWindow.Left,
            top: info.srWindow.Top,
            right: info.srWindow.Right,
            bottom: info.srWindow.Bottom,
            max_x: info.dwMaximumWindowSize.X,
            max_y: info.dwMaximumWindowSize.Y,
        })
    }

    /// Mirrors `setBuffer()`: resizes the console screen buffer.
    ///
    /// `columns` maps to `COORD.X` (buffer width) and `rows` maps to
    /// `COORD.Y` (buffer height) — `SetConsoleScreenBufferSize` takes
    /// `(X, Y)`, i.e. `(columns, rows)`, *not* `(rows, columns)`.
    ///
    /// Either argument may be `None` (only one of `--buffer-column` /
    /// `--buffer-row` given on the CLI); the missing axis falls back to the
    /// console's *current* size for that axis, matching the Python
    /// original's `if not rows: rows = width`. Win32 requires both
    /// dimensions to be positive and rejects a buffer smaller than the
    /// current visible window rect — passing `0` for an unset axis, or a
    /// value smaller than the window, both fail with
    /// `ERROR_INVALID_PARAMETER` (87), so we clamp against both floors.
    pub fn set_buffer(&self, columns: Option<i16>, rows: Option<i16>) -> Result<()> {
        let current = self.buffer_info()?;
        let win_width = (current.right - current.left + 1).max(1);
        let win_height = (current.bottom - current.top + 1).max(1);

        let columns = columns.unwrap_or(current.width).max(1).max(win_width);
        let rows = rows.unwrap_or(current.height).max(1).max(win_height);

        let size = COORD { X: columns, Y: rows };
        let result = unsafe { SetConsoleScreenBufferSize(self.handle, size) };
        if result.is_ok() {
            return Ok(());
        }
        // Retry once against a freshly-fetched STDOUT handle, matching the
        // original's `handle = self.hdl` retry.
        let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }
            .map_err(|_| DcmdError::Win32Call("GetStdHandle", last_error()))?;
        unsafe { SetConsoleScreenBufferSize(handle, size) }
            .map_err(|_| DcmdError::Win32Call("SetConsoleScreenBufferSize", last_error()))
    }

    /// Mirrors `setPosition()`: resizes the visible console window rect
    /// within the (possibly larger) screen buffer. Not currently wired to
    /// a CLI flag (the upstream Python `usage()` never called it either),
    /// kept for API parity and potential future library use.
    #[allow(dead_code)]
    pub fn set_window_rect(&self, left: i16, top: i16, right: i16, bottom: i16) -> Result<()> {
        let rect = SMALL_RECT {
            Left: left,
            Top: top,
            Right: right,
            Bottom: bottom,
        };
        unsafe { SetConsoleWindowInfo(self.handle, true, &rect) }
            .map_err(|_| DcmdError::Win32Call("SetConsoleWindowInfo", last_error()))
    }

    /// Mirrors `changeFont()`.
    pub fn set_font(&self, index: u32, width: i16, height: i16, family: u32, weight: u32, name: &str) -> Result<()> {
        let mut wide: [u16; 32] = [0; 32];
        for (dst, src) in wide.iter_mut().zip(name.encode_utf16().take(31)) {
            *dst = src;
        }
        let mut font = CONSOLE_FONT_INFOEX {
            cbSize: std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32,
            nFont: index,
            dwFontSize: COORD { X: width, Y: height },
            FontFamily: family,
            FontWeight: weight,
            FaceName: wide,
        };
        unsafe { SetCurrentConsoleFontEx(self.handle, false, &mut font) }
            .map_err(|_| DcmdError::Win32Call("SetCurrentConsoleFontEx", last_error()))
    }
}

fn last_error() -> u32 {
    unsafe { windows::Win32::Foundation::GetLastError().0 }
}
