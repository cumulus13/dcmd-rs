//! Shared, platform-agnostic data types used by both the real Win32 backend
//! (`win/`) and the non-Windows stub backend (`stub.rs`).

/// A rectangle in screen coordinates: (left, top, right, bottom).
pub type Rect = (i32, i32, i32, i32);

/// Info about a single top-level window, mirroring what the original
/// Python `getListWindows()` collected per-entry.
#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub rect: Rect,
    pub pid: u32,
    pub tid: u32,
    /// Raw HWND value, stored as isize so it is usable on non-Windows stubs too.
    pub hwnd: isize,
    pub visible: bool,
}

impl WindowInfo {
    pub fn width(&self) -> i32 {
        self.rect.2 - self.rect.0
    }
    pub fn height(&self) -> i32 {
        self.rect.3 - self.rect.1
    }
}

/// Console screen buffer info, mirroring `getBuffer()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BufferInfo {
    pub width: i16,
    pub height: i16,
    pub cursor_x: i16,
    pub cursor_y: i16,
    pub attributes: u16,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub max_x: i16,
    pub max_y: i16,
}

/// A resolved process match, mirroring `getListProcess()`.
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cmdline: Vec<String>,
}

/// Special positional keywords accepted by `-x/-y` (`right`, `left`, `top`,
/// `bottom`, `center`), same as the Python implementation's string presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosKeyword {
    Left,
    Right,
    Top,
    Bottom,
    Center,
}

impl PosKeyword {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "left" | "l" => Some(Self::Left),
            "right" | "r" => Some(Self::Right),
            "top" | "t" => Some(Self::Top),
            "bottom" | "button" | "b" => Some(Self::Bottom),
            "center" | "c" => Some(Self::Center),
            _ => None,
        }
    }
}

/// A parsed `-x`/`-y` value: either an explicit pixel coordinate or a
/// positional keyword.
#[derive(Debug, Clone, Copy)]
pub enum PosValue {
    Pixels(i32),
    Keyword(PosKeyword),
}

impl PosValue {
    pub fn parse(s: &str) -> Self {
        if let Some(kw) = PosKeyword::parse(s) {
            PosValue::Keyword(kw)
        } else if let Ok(n) = s.parse::<i32>() {
            PosValue::Pixels(n)
        } else {
            // Fall back to 0 for garbage input, matching the Python
            // `try/except -> keep default` behaviour.
            PosValue::Pixels(0)
        }
    }
}

/// Splits a list of raw CLI filter tokens into (names, pids), matching the
/// Python pattern `str(i).isdigit() -> pid else name`.
pub fn split_filters(filters: &[String]) -> (Vec<String>, Vec<u32>) {
    let mut names = Vec::new();
    let mut pids = Vec::new();
    for f in filters {
        if let Ok(pid) = f.parse::<u32>() {
            pids.push(pid);
        } else {
            names.push(f.clone());
        }
    }
    (names, pids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pos_keyword_parses_common_aliases() {
        assert_eq!(PosKeyword::parse("right"), Some(PosKeyword::Right));
        assert_eq!(PosKeyword::parse("R"), Some(PosKeyword::Right));
        assert_eq!(PosKeyword::parse("left"), Some(PosKeyword::Left));
        assert_eq!(PosKeyword::parse("button"), Some(PosKeyword::Bottom));
        assert_eq!(PosKeyword::parse("bottom"), Some(PosKeyword::Bottom));
        assert_eq!(PosKeyword::parse("top"), Some(PosKeyword::Top));
        assert_eq!(PosKeyword::parse("center"), Some(PosKeyword::Center));
        assert_eq!(PosKeyword::parse("nonsense"), None);
    }

    #[test]
    fn pos_value_prefers_keyword_over_number() {
        assert!(matches!(PosValue::parse("right"), PosValue::Keyword(PosKeyword::Right)));
        assert!(matches!(PosValue::parse("123"), PosValue::Pixels(123)));
        // Garbage falls back to 0, matching the Python try/except default.
        assert!(matches!(PosValue::parse("garbage"), PosValue::Pixels(0)));
    }

    #[test]
    fn split_filters_separates_names_and_pids() {
        let input = vec!["notepad".to_string(), "1234".to_string(), "Chrome".to_string()];
        let (names, pids) = split_filters(&input);
        assert_eq!(names, vec!["notepad".to_string(), "Chrome".to_string()]);
        assert_eq!(pids, vec![1234]);
    }

    #[test]
    fn window_info_computes_dimensions() {
        let w = WindowInfo {
            title: "Test".into(),
            rect: (10, 20, 110, 220),
            pid: 1,
            tid: 1,
            hwnd: 0,
            visible: true,
        };
        assert_eq!(w.width(), 100);
        assert_eq!(w.height(), 200);
    }
}
