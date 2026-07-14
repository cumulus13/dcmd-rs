//! dcmd - Windows console & window management CLI.
//!
//! A Rust port of the original Python `dcmd.py`: resize/move the console
//! window, pin windows always-on-top, hide/show/minimize/maximize/restore
//! windows by name or PID, change the console font, and inspect/resize the
//! console screen buffer.

mod cli;
mod error;
mod types;

#[cfg(windows)]
mod win;

use clap::Parser;
use colored::Colorize;

fn main() {
    let cli = cli::Cli::parse();

    let default_level = if cli.debug { "debug" } else { "warn" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(default_level)).init();

    #[cfg(windows)]
    {
        if let Err(e) = win::run(cli) {
            eprintln!("{} {e}", "error:".red().bold());
            std::process::exit(1);
        }
    }

    #[cfg(not(windows))]
    {
        let _ = cli;
        eprintln!(
            "{}",
            "dcmd manipulates the Win32 console/window APIs and only runs on Windows."
                .yellow()
        );
        std::process::exit(1);
    }
}
