use clap::Parser;
use clap_color_help::default_styles;
/// dcmd - Windows console & window management CLI.
///
/// Resize/move the console window, pin windows always-on-top, hide/show/
/// minimize/maximize/restore windows by name or PID, change the console
/// font, and inspect/resize the console screen buffer.
#[derive(Parser, Debug)]
#[command(name = "dcmd", version, about, long_about = None, styles=default_styles())]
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

    /// Print the current console screen buffer info
    #[arg(long = "get-buffer")]
    pub get_buffer: bool,

    /// Set screen buffer columns
    #[arg(long = "buffer-column")]
    pub buffer_column: Option<i16>,

    /// Set screen buffer rows
    #[arg(long = "buffer-row")]
    pub buffer_row: Option<i16>,

    /// Change console font name
    #[arg(short = 'f', long, default_value = "Consolas")]
    pub font: String,

    /// Change console font size (height)
    #[arg(long = "font-size", default_value_t = 13)]
    pub font_size: i16,

    /// Change console font weight (e.g. 400 regular, 700 bold)
    #[arg(long = "font-bold", default_value_t = 400)]
    pub font_bold: u32,

    /// List all named/titled windows
    #[arg(short = 'l', long = "list-window")]
    pub list_window: bool,

    /// List currently hidden windows
    #[arg(long = "list-window-hide")]
    pub list_window_hide: bool,

    /// List every top-level window, including untitled/system ones
    #[arg(long = "list-all-window")]
    pub list_all_window: bool,

    /// Pin a window always-on-top by name
    #[arg(short = 't', long = "always-top")]
    pub always_top: Option<String>,

    /// Unpin a window (by name) from always-on-top
    #[arg(long = "not-always-top")]
    pub not_always_top: Option<String>,

    /// Pin *this* console window always-on-top
    #[arg(short = 'T', long = "always-top-this")]
    pub always_top_this: bool,

    /// Unpin *this* console window from always-on-top
    #[arg(long = "not-always-top-this")]
    pub not_always_top_this: bool,

    /// Print the screen size
    #[arg(long = "get-screensize")]
    pub get_screensize: bool,

    /// Print this console window's current size/position
    #[arg(long = "get-current-size")]
    pub get_current_size: bool,

    /// Hide window(s) by name or PID
    #[arg(long, num_args = 0.., value_name = "NAME|PID")]
    pub hide: Option<Vec<String>>,

    /// Show window(s) by name or PID ("all" shows every hidden window)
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
