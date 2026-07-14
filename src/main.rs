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

use clap::{CommandFactory, Parser};
use colored::Colorize;
use clap_version_flag::colorful_version;

fn main() {
    let os_args: Vec <String> = std::env::args().collect();
    if os_args.len() > 2 && (os_args[1] == "-V" || os_args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }
    
    // Mirrors the original Python `usage()`: with zero arguments, print
    // help and exit immediately rather than silently doing nothing (every
    // flag is optional, so clap alone won't trigger a "missing args" error).
    if std::env::args().count() <= 1 {
        let _ = cli::Cli::command().print_help();
        println!();
        return;
    }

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
