//! Real Win32-backed implementation. Only compiled `#[cfg(windows)]`.

pub mod console;
pub mod manager;
pub mod process;
pub mod window;

pub use manager::run;
