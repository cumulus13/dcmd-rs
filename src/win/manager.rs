//! High-level orchestration: turns parsed CLI args into calls against
//! `window.rs` / `console.rs` / `process.rs`. Mirrors the Python
//! `dcmd.usage()` dispatch plus `setHide`/`setShow`/`setTop`/`setMinimize`/
//! `setMaximize`/`setRestore`/`listHide`.

use std::io::{self, Write};
use std::time::Duration;

use colored::Colorize;
use log::debug;

use crate::cli::Cli;
use crate::error::{DcmdError, Result};
use crate::types::{split_filters, PosValue, WindowInfo};

use super::console::Console;
use super::process;
use super::window::{self, hwnd_of};

/// Matches a window title against a filter token the way the original
/// Python did (`if i.lower() == x[0].lower(): ... else: if i.lower() in
/// x[0].lower() and not 'administrator' in x[0].lower(): ...`): an *exact*
/// (case-insensitive) title match always counts — even if that title
/// happens to contain "administrator" (e.g. the user typed the full title
/// of an elevated window on purpose). A *substring* match only counts if
/// the title does **not** contain "administrator", so a loose filter like
/// `-t notepad` doesn't also grab an elevated "Administrator: notepad"
/// duplicate window.
fn title_matches(title: &str, needle: &str) -> bool {
    let t = title.to_lowercase();
    let n = needle.to_lowercase();
    t == n || (t.contains(&n) && !t.contains("administrator"))
}

pub fn run(cli: Cli) -> Result<()> {
    if let Some(secs) = cli.wait {
        debug!("waiting {secs}s before executing");
        std::thread::sleep(Duration::from_secs_f64(secs.max(0.0)));
    }

    if let Some(find) = &cli.find {
        do_find(find)?;
    }

    let any_size_arg =
        cli.width.is_some() || cli.height.is_some() || cli.xpos.is_some() || cli.ypos.is_some() || cli.center;
    if any_size_arg {
        do_resize(&cli)?;
    }

    if let Some(names) = &cli.maximize {
        apply(names, window::maximize, "maximized")?;
    }
    if let Some(names) = &cli.minimize {
        apply(names, window::minimize, "minimized")?;
    }
    if let Some(names) = &cli.restore {
        apply(names, window::restore, "restored")?;
    }
    if cli.list_window_hide {
        list_hidden();
    }
    if let Some(names) = &cli.hide {
        apply(names, window::hide, "hidden")?;
    }
    if let Some(names) = &cli.show {
        apply(names, window::show, "shown")?;
    }

    if cli.get_buffer {
        print_buffer_info()?;
    }
    if cli.get_current_size {
        print_current_size()?;
    }
    if cli.buffer_column.is_some() || cli.buffer_row.is_some() {
        let console = Console::new()?;
        console.set_buffer(cli.buffer_column, cli.buffer_row)?;
    }

    // The original always applies font settings (they carry defaults), so
    // we do too, unless the user gave literally none of the three flags on
    // the command line and there's nothing else to do — kept unconditional
    // to match upstream behaviour exactly.
    {
        let console = Console::new()?;
        console.set_font(12, 11, cli.font_size, 54, cli.font_bold, &cli.font)?;
    }

    if cli.list_window {
        print_window_list(false);
    }
    if cli.list_all_window {
        print_window_list(true);
    }

    if let Some(name) = &cli.always_top {
        do_top(Some(name), false)?;
    }
    if let Some(name) = &cli.not_always_top {
        do_top(Some(name), true)?;
    }
    if cli.always_top_this {
        do_top(None, false)?;
    }
    if cli.not_always_top_this {
        do_top(None, true)?;
    }

    if cli.get_screensize {
        let (w, h) = window::screen_size();
        println!("{w} x {h}");
    }

    Ok(())
}

// ---------------------------------------------------------------------
// Resize / reposition
// ---------------------------------------------------------------------

fn do_resize(cli: &Cli) -> Result<()> {
    let hwnd = Console::foreground_window();
    let (screen_w, screen_h) = window::screen_size();
    let rect = window::window_rect(hwnd)?;
    let (x0, y0, w0, h0) = (rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top);

    let mut width = cli.width.unwrap_or(w0).clamp(100, screen_w);
    let mut height = cli.height.unwrap_or(h0).clamp(50, screen_h);

    let xk = cli.xpos.as_deref().map(PosValue::parse);
    let yk = cli.ypos.as_deref().map(PosValue::parse);

    let mut x = match xk {
        Some(PosValue::Pixels(n)) => n,
        _ => x0,
    };
    let mut y = match yk {
        Some(PosValue::Pixels(n)) => n,
        _ => y0,
    };

    use crate::types::PosKeyword::*;
    let kw = |v: Option<PosValue>| match v {
        Some(PosValue::Keyword(k)) => Some(k),
        _ => None,
    };
    if let Some(k) = kw(xk) {
        match k {
            Right => x = screen_w - width,
            Left => x = 0,
            Bottom => y = screen_h - height,
            Top => y = 30,
            Center => {
                x = screen_w / 3;
                y = screen_h / 10;
            }
        }
    }
    if let Some(k) = kw(yk) {
        match k {
            Right => x = screen_w - width,
            Left => x = 0,
            Bottom => y = screen_h - height,
            Top => y = 30,
            Center => {
                x = screen_w / 3;
                y = screen_h / 10;
            }
        }
    }
    if cli.center {
        x = screen_w / 3;
        y = screen_h / 10;
    }

    x = x.max(0);
    y = y.max(0);
    width = width.max(100);
    height = height.max(50);

    window::move_window(hwnd, x, y, width, height)?;
    Ok(())
}

fn print_current_size() -> Result<()> {
    let hwnd = Console::foreground_window();
    let rect = window::window_rect(hwnd)?;
    println!("WIDTH  = {}", rect.right - rect.left);
    println!("HEIGHT = {}", rect.bottom - rect.top);
    println!("X      = {}", rect.left);
    println!("Y      = {}", rect.top);
    Ok(())
}

fn print_buffer_info() -> Result<()> {
    let console = Console::new()?;
    let b = console.buffer_info()?;
    println!("WIDTH  = {}", b.width);
    println!("HEIGHT = {}", b.height);
    println!("CURX   = {}", b.cursor_x);
    println!("CURY   = {}", b.cursor_y);
    println!("WATTR  = {}", b.attributes);
    println!("LEFT   = {}", b.left);
    println!("RIGHT  = {}", b.right);
    println!("TOP    = {}", b.top);
    println!("BOTTOM = {}", b.bottom);
    println!("MAX-X  = {}", b.max_x);
    println!("MAX-Y  = {}", b.max_y);
    Ok(())
}

// ---------------------------------------------------------------------
// Window listing
// ---------------------------------------------------------------------

fn print_window_list(all: bool) {
    for w in window::enum_windows(all) {
        println!(
            "{} [{:?}] [{:?}] [{}] ({})",
            w.title.bright_white(),
            w.rect,
            (w.tid, w.pid),
            w.hwnd,
            if w.visible { 1 } else { 0 }
        );
    }
}

fn list_hidden() {
    let hidden: Vec<WindowInfo> = window::enum_windows(false).into_iter().filter(|w| !w.visible).collect();
    for (n, w) in hidden.iter().enumerate() {
        println!(
            "{} {} [{}] ({})",
            format!("{:02}.", n + 1).cyan(),
            w.title.white().on_blue(),
            w.pid.to_string().white().on_red(),
            w.hwnd.to_string().bold().green()
        );
    }
}

fn do_find(query: &str) -> Result<()> {
    // `process::list_processes` already treats a purely-numeric token as a
    // PID match and any other token as a name/cmdline substring match, so
    // no special-casing is needed here.
    let procs = process::list_processes(Some(&[query.to_string()]));
    let windows = window::enum_windows(false);
    let mut n = 1;
    for p in &procs {
        if p.name.to_lowercase().ends_with(".exe") {
            let parent = windows
                .iter()
                .find(|w| w.pid == p.pid)
                .map(|w| w.hwnd)
                .unwrap_or(0);
            println!(
                "{:02}. {} {} {} {} {} {} {}",
                n,
                p.name.bright_red(),
                "PID:".blue(),
                p.pid.to_string().yellow(),
                "HANDLE:".blue(),
                parent.to_string().red(),
                "CMD:".blue(),
                p.cmdline.join(" ").green()
            );
            n += 1;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------
// Always-on-top
// ---------------------------------------------------------------------

fn do_top(name: Option<&str>, normal: bool) -> Result<()> {
    let hwnd = match name {
        Some(name) => {
            let matches: Vec<WindowInfo> = window::enum_windows(false)
                .into_iter()
                .filter(|w| title_matches(&w.title, name))
                .collect();
            match select_one(&matches, "Select number to top")? {
                Some(w) => hwnd_of(w.hwnd),
                None => return Ok(()),
            }
        }
        None => Console::foreground_window(),
    };
    window::set_topmost_inplace(hwnd, !normal)
}

// ---------------------------------------------------------------------
// Name/PID-filtered bulk operations (hide/show/minimize/maximize/restore)
// ---------------------------------------------------------------------

/// Resolves `filters` (names and/or PIDs) against currently-known windows,
/// then applies `action` to every match, matching the Python
/// setHide/setShow/etc. "prefer PID match, else name match, else prompt"
/// cascade — simplified here to: resolve candidates, then if there's more
/// than one, ask interactively (supports `all`).
fn apply(filters: &[String], action: fn(windows::Win32::Foundation::HWND), verb: &str) -> Result<()> {
    let (names, pids) = split_filters(filters);
    let all_windows = window::enum_windows(false);

    let matches: Vec<WindowInfo> = all_windows
        .into_iter()
        .filter(|w| {
            if pids.contains(&w.pid) {
                return true;
            }
            if names.is_empty() {
                return false;
            }
            names.iter().any(|n| title_matches(&w.title, n))
        })
        .collect();

    if matches.is_empty() {
        eprintln!("{}", format!("no window matched: {filters:?}").yellow());
        return Ok(());
    }

    let selection = select_many(&matches, &format!("Select number to {verb}"))?;
    for w in &selection {
        action(hwnd_of(w.hwnd));
    }
    println!("{}", format!("{} window(s) {verb}.", selection.len()).green());
    Ok(())
}

/// Prints numbered candidates and reads a single selection from stdin.
/// Returns `None` if there was nothing to select (caller should no-op).
fn select_one<'a>(matches: &'a [WindowInfo], prompt: &str) -> Result<Option<&'a WindowInfo>> {
    if matches.is_empty() {
        return Ok(None);
    }
    if matches.len() == 1 {
        return Ok(Some(&matches[0]));
    }
    for (n, w) in matches.iter().enumerate() {
        println!("{}. {}", n + 1, w.title);
    }
    print!("{prompt}: ");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let idx: usize = line.trim().parse().map_err(|_| {
        DcmdError::InvalidSelection(line.trim().to_string())
    })?;
    matches
        .get(idx.wrapping_sub(1))
        .map(Some)
        .ok_or_else(|| DcmdError::InvalidSelection(line.trim().to_string()))
}

/// Same as `select_one` but supports typing `all` to select every match,
/// mirroring the Python `elif q == 'all'` branches used throughout.
fn select_many<'a>(matches: &'a [WindowInfo], prompt: &str) -> Result<Vec<&'a WindowInfo>> {
    if matches.len() <= 1 {
        return Ok(matches.iter().collect());
    }
    for (n, w) in matches.iter().enumerate() {
        println!("{}. {} [{}]", n + 1, w.title, w.pid);
    }
    print!("{prompt} [all = every match]: ");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let trimmed = line.trim();
    if trimmed.eq_ignore_ascii_case("all") {
        return Ok(matches.iter().collect());
    }
    let idx: usize = trimmed
        .parse()
        .map_err(|_| DcmdError::InvalidSelection(trimmed.to_string()))?;
    matches
        .get(idx.wrapping_sub(1))
        .map(|w| vec![w])
        .ok_or_else(|| DcmdError::InvalidSelection(trimmed.to_string()))
}
