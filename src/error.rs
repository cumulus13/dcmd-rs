use thiserror::Error;

#[derive(Debug, Error)]
pub enum DcmdError {
    #[error("win32 call `{0}` failed (GetLastError = {1})")]
    Win32Call(&'static str, u32),

    #[error("invalid selection: {0}")]
    InvalidSelection(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, DcmdError>;
