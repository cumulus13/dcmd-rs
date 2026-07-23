use clap::Parser;
use clap_color_help::default_styles;
/// dcmd - Windows console & window management CLI.
///
/// Resize/move the console window, pin windows always-on-top, hide/show/
/// minimize/maximize/restore windows by name or PID, change the console
/// font, and inspect/resize the console screen buffer.
#[derive(Parser, Debug)]
#[command(
    name = "dcmd",
    version,
    about,
    long_about = None,
    styles=default_styles(),
    after_help = "\
SHORT ALIASES (expanded to the long flag above before parsing):
  -gb   --get-buffer          -bc   --buffer-column
  -br   --buffer-row          -fs   --font-size
  -fb   --font-bold           -lh   --list-window-hide
  -la   --list-all-window     -nt   --not-always-top
  -nT   --not-always-top-this -gS   --get-screensize
  -gs   --get-current-size    -hd   --hide
  -sw   --show (same as -s)"
)]
pub struct Cli {
    /// Set console window width (pixels)
    #[arg(short = 'W', long)]
    pub width: Option<i32>,

    /// Set console window height (pixels)
    #[arg(short = 'H', long)]
    pub height: Option<i32>,

    /// X position: a number, or one of left/right/center
    #[arg(short = 'x', long)]
    pub xpos: Option<String>,

    /// Y position: a number, or one of top/bottom/center
    #[arg(short = 'y', long)]
    pub ypos: Option<String>,

    /// Bypass X/Y and center the window
    #[arg(short = 'c', long)]
    pub center: bool,

    /// Print the current console screen buffer info [short: -gb]
    #[arg(long = "get-buffer")]
    pub get_buffer: bool,

    /// Set screen buffer columns [short: -bc]
    #[arg(long = "buffer-column")]
    pub buffer_column: Option<i16>,

    /// Set screen buffer rows [short: -br]
    #[arg(long = "buffer-row")]
    pub buffer_row: Option<i16>,

    /// Change console font name
    #[arg(short = 'f', long, default_value = "Consolas")]
    pub font: String,

    /// Change console font size (height) [short: -fs]
    #[arg(long = "font-size", default_value_t = 13)]
    pub font_size: i16,

    /// Change console font weight (e.g. 400 regular, 700 bold) [short: -fb]
    #[arg(long = "font-bold", default_value_t = 400)]
    pub font_bold: u32,

    /// List all named/titled windows
    #[arg(short = 'l', long = "list-window")]
    pub list_window: bool,

    /// List currently hidden windows [short: -lh]
    #[arg(long = "list-window-hide")]
    pub list_window_hide: bool,

    /// List every top-level window, including untitled/system ones [short: -la]
    #[arg(long = "list-all-window")]
    pub list_all_window: bool,

    /// Pin a window always-on-top by name
    #[arg(short = 't', long = "always-top")]
    pub always_top: Option<String>,

    /// Unpin a window (by name) from always-on-top [short: -nt]
    #[arg(long = "not-always-top")]
    pub not_always_top: Option<String>,

    /// Pin *this* console window always-on-top
    #[arg(short = 'T', long = "always-top-this")]
    pub always_top_this: bool,

    /// Unpin *this* console window from always-on-top [short: -nT]
    #[arg(long = "not-always-top-this")]
    pub not_always_top_this: bool,

    /// Print the screen size [short: -gS (uppercase S)]
    #[arg(long = "get-screensize")]
    pub get_screensize: bool,

    /// Print this console window's current size/position [short: -gs (lowercase s)]
    #[arg(long = "get-current-size")]
    pub get_current_size: bool,

    /// Hide window(s) by name or PID [short: -hd]
    #[arg(long, num_args = 0.., value_name = "NAME|PID")]
    pub hide: Option<Vec<String>>,

    /// Show window(s) by name or PID ("all" shows every hidden window) [also: -sw]
    #[arg(short = 's', long = "show", num_args = 0.., value_name = "NAME|PID|all")]
    pub show: Option<Vec<String>>,

    /// Maximize window(s) by name or PID
    #[arg(short = 'M', long, num_args = 0.., value_name = "NAME|PID")]
    pub maximize: Option<Vec<String>>,

    /// Minimize window(s) by name or PID
    #[arg(short = 'm', long, num_args = 0.., value_name = "NAME|PID")]
    pub minimize: Option<Vec<String>>,

    /// Restore & bring window(s) to front, by name or PID
    #[arg(short = 'r', long, num_args = 0.., value_name = "NAME|PID")]
    pub restore: Option<Vec<String>>,

    /// Find a process by name or PID
    #[arg(short = 'F', long)]
    pub find: Option<String>,

    /// Wait N seconds before executing
    #[arg(long, value_name = "SECONDS")]
    pub wait: Option<f64>,

    /// Enable verbose debug logging
    #[arg(short = 'd', long)]
    pub debug: bool,
}
