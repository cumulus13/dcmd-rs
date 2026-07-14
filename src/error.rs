use thiserror::Error;

#[derive(Debug, Error)]
pub enum DcmdError {
    #[error("this operation is only supported on Windows")]
    NotWindows,

    #[error("win32 call `{0}` failed (GetLastError = {1})")]
    Win32Call(&'static str, u32),

    #[error("no window matched filter: {0:?}")]
    NoWindowMatch(Vec<String>),

    #[error("invalid selection: {0}")]
    InvalidSelection(String),

    #[error("invalid numeric value for `{field}`: {value}")]
    InvalidNumber { field: &'static str, value: String },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, DcmdError>;
