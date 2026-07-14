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

    /// Mirrors `setBuffer()`: resizes the screen buffer (rows/columns).
    /// Falls back to re-querying the buffer info once, same as the
    /// Python double-try/except dance, then surfaces the error instead of
    /// shelling out to `mode.com` (`os.system("mo ...")`), which was a
    /// last-ditch, best-effort fallback in the original script.
    pub fn set_buffer(&self, rows: i16, columns: i16) -> Result<()> {
        let size = COORD {
            X: rows,
            Y: columns,
        };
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
        unsafe { SetConsoleWindowInfo(self.handle, true.into(), &rect) }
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
        unsafe { SetCurrentConsoleFontEx(self.handle, false.into(), &mut font) }
            .map_err(|_| DcmdError::Win32Call("SetCurrentConsoleFontEx", last_error()))
    }
}

fn last_error() -> u32 {
    unsafe { windows::Win32::Foundation::GetLastError().0 }
}
