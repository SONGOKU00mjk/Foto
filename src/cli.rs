// SPDX-License-Identifier: GPL-3.0-only
//! Command-line interface.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Parser)]
#[command(
    name = "foto",
    version,
    about = "A fast, image-aware Wayland launcher",
    long_about = "foto is an application launcher and wallpaper picker for wlr-layer-shell compositors (niri, sway, Hyprland). It is configured in KDL at ~/.config/foto/config.kdl."
)]
pub struct Cli {
    /// Load configuration from PATH instead of the XDG default.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Read entries from stdin and print the selection (fuzzel compatible).
    #[arg(long)]
    pub dmenu: bool,

    /// With --dmenu, print the zero-based index instead of the line.
    #[arg(long)]
    pub index: bool,

    /// Prompt string (default "> ").
    #[arg(long, value_name = "TEXT")]
    pub prompt: Option<String>,

    /// Text-input dialog: print the typed text without reading stdin.
    #[arg(long = "prompt-only", value_name = "TEXT", conflicts_with = "dmenu")]
    pub prompt_only: Option<String>,

    /// Placeholder shown when the query is empty.
    #[arg(long, value_name = "TEXT")]
    pub placeholder: Option<String>,

    /// Visible lines in list mode.
    #[arg(long, value_name = "N")]
    pub lines: Option<u32>,

    /// Window width in pixels (overrides the config).
    #[arg(long, value_name = "PX")]
    pub width: Option<u32>,

    /// Window height in pixels (overrides the config).
    #[arg(long, value_name = "PX")]
    pub height: Option<u32>,

    /// Output (monitor) name to appear on.
    #[arg(long, value_name = "NAME")]
    pub output: Option<String>,

    /// Layer-shell namespace (default from config).
    #[arg(long, value_name = "NAME", global = true)]
    pub namespace: Option<String>,

    /// Do not render application icons.
    #[arg(long = "no-icons")]
    pub no_icons: bool,

    /// Icon theme name to use.
    #[arg(long = "icon-theme", value_name = "NAME")]
    pub icon_theme: Option<String>,

    /// Select the first entry matching TEXT at startup.
    #[arg(long, value_name = "TEXT")]
    pub select: Option<String>,

    /// Select the entry at this zero-based index at startup.
    #[arg(long = "select-index", value_name = "N")]
    pub select_index: Option<usize>,

    /// Mask the query (password mode). The optional value is the mask character.
    #[arg(long, value_name = "CHAR", num_args = 0..=1, default_missing_value = "*")]
    pub password: Option<String>,

    /// Pre-fill the search input with TEXT.
    #[arg(long, value_name = "TEXT")]
    pub search: Option<String>,

    /// Accepted for fuzzel compatibility; the first match is always selected.
    #[arg(long = "auto-select")]
    pub auto_select: bool,

    /// Message shown above the list (same as fuzzel).
    #[arg(long, value_name = "TEXT")]
    pub mesg: Option<String>,

    /// Theme name to apply (overrides the config).
    #[arg(long, value_name = "NAME", global = true)]
    pub theme: Option<String>,

    /// Validate the configuration and exit (0 ok, 1 invalid).
    #[arg(long = "check-config")]
    pub check_config: bool,

    /// Render the first frame, print the latency and exit.
    #[arg(long = "bench-startup", global = true)]
    pub bench_startup: bool,

    /// Log level: error, warn, info, debug, trace.
    #[arg(long, default_value = "warn", value_name = "LEVEL", global = true)]
    pub log_level: String,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// Check the environment and print a report.
    Doctor {
        /// Machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Inspect the configuration.
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Internal: run the native wallpaper background daemon.
    #[command(hide = true)]
    WallDaemon,
    /// Browse wallpapers or apply one without opening the picker.
    Wallpaper {
        #[command(subcommand)]
        action: Option<WallpaperAction>,
        /// Wallpaper directory (overrides the config).
        #[arg(long, value_name = "DIR")]
        dir: Option<PathBuf>,
        /// Output name for the apply operation.
        #[arg(long, value_name = "NAME")]
        output: Option<String>,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum ConfigAction {
    /// Print the configuration file path.
    Path,
    /// Print the effective configuration.
    Print,
    /// Write the fully commented example configuration.
    Init {
        /// Back up an existing file and replace it.
        #[arg(long)]
        force: bool,
        /// Do nothing when the file already exists.
        #[arg(long = "if-missing")]
        if_missing: bool,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum WallpaperAction {
    /// Apply a specific image immediately.
    Set { path: PathBuf },
    /// Apply the next image in the configured directory.
    Next,
    /// Apply a random image.
    Random,
    /// Print the current wallpaper path and exit.
    Current,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub dmenu: bool,
    pub index: bool,
    pub prompt: Option<String>,
    pub prompt_only: Option<String>,
    pub placeholder: Option<String>,
    pub lines: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub output: Option<String>,
    pub no_icons: bool,
    pub select: Option<String>,
    pub select_index: Option<usize>,
    pub password: Option<char>,
    pub search: Option<String>,
    pub auto_select: bool,
    pub mesg: Option<String>,
    pub bench_startup: bool,
    pub wallpaper: bool,
}

impl From<&Cli> for Options {
    fn from(cli: &Cli) -> Self {
        Self {
            dmenu: cli.dmenu,
            index: cli.index,
            prompt: cli.prompt.clone(),
            prompt_only: cli.prompt_only.clone(),
            placeholder: cli.placeholder.clone(),
            lines: cli.lines,
            width: cli.width,
            height: cli.height,
            output: cli.output.clone(),
            no_icons: cli.no_icons,
            select: cli.select.clone(),
            select_index: cli.select_index,
            password: cli.password.as_ref().and_then(|mask| mask.chars().next()),
            search: cli.search.clone(),
            auto_select: cli.auto_select,
            mesg: cli.mesg.clone(),
            bench_startup: cli.bench_startup,
            wallpaper: false,
        }
    }
}
