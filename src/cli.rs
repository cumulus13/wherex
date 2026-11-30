//! Command line definition (clap derive).

use clap::{Parser, ValueEnum};
use clap_color_help::default_styles;

/// When to colorize output.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum ColorWhen {
    /// Colors on a terminal, off in pipes (default)
    Auto,
    /// Always emit colors and decorations, even in pipes
    Always,
    /// Never emit colors
    Never,
}

const AFTER_HELP: &str = "\
EXAMPLES:
  wherex git                  locate `git` in PATH (like `where` / `which -a`)
  wherex -l python3           ... with type, size, permissions and mtime
  wherex -p myscript          ... with a syntax-highlighted preview (like `bat`)
  wherex -w ls                whereis-style: binaries + man pages + sources
  wherex 'py*' '*.sh'         glob patterns
  echo \"git cargo\" | wherex   read names from stdin
  wherex --json git | jq      machine readable
  wherex --doctor             diagnose your PATH

ENVIRONMENT:
  WHEREX_THEME      default preview theme (see --list-themes)
  WHEREX_NO_EMOJI   disable emoji
  NO_COLOR          disable colors";

/// Command line arguments.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "wherex",
    version,
    author,
    about = "Supercharged where / whereis / which: locate commands with colors, emoji, preview and pipes",
    after_help = AFTER_HELP,
    styles = default_styles()
)]
pub struct Cli {
    /// Command names or glob patterns to locate (use `-` to read names from stdin)
    #[arg(value_name = "NAME")]
    pub names: Vec<String>,

    /// Only the first match per name (like `which`)
    #[arg(short = '1', long)]
    pub first: bool,

    /// Show type, size, permissions and modification time
    #[arg(short, long)]
    pub long: bool,

    /// Resolve symlinks and print the real path
    #[arg(short = 'L', long)]
    pub resolve: bool,

    /// Syntax-highlighted preview of each match (scripts, batch files, configs...)
    #[arg(short, long)]
    pub preview: bool,

    /// Number of preview lines (0 = whole file)
    #[arg(short = 'n', long, default_value_t = 40, value_name = "N")]
    pub lines: usize,

    /// Preview the whole file (same as `-n 0`)
    #[arg(long)]
    pub full: bool,

    /// Hide line numbers in the preview
    #[arg(long)]
    pub no_numbers: bool,

    /// Hex dump binaries in the preview instead of skipping them
    #[arg(long)]
    pub hex: bool,

    /// Preview color theme
    #[arg(long, value_name = "THEME")]
    pub theme: Option<String>,

    /// List available preview themes and exit
    #[arg(long)]
    pub list_themes: bool,

    /// whereis mode: also search man pages and sources
    #[arg(short = 'w', long)]
    pub whereis: bool,

    /// whereis mode: binaries only
    #[arg(short = 'b', long)]
    pub bin: bool,

    /// whereis mode: man pages only
    #[arg(short = 'm', long)]
    pub man: bool,

    /// whereis mode: sources only
    #[arg(short = 's', long)]
    pub src: bool,

    /// Output JSON
    #[arg(long)]
    pub json: bool,

    /// Separate results with NUL (for `xargs -0`)
    #[arg(short = '0', long)]
    pub null: bool,

    /// Plain output: no emoji, no decorations (default when piped)
    #[arg(long)]
    pub plain: bool,

    /// When to use colors
    #[arg(long, value_enum, default_value_t = ColorWhen::Auto, value_name = "WHEN")]
    pub color: ColorWhen,

    /// Disable emoji
    #[arg(long)]
    pub no_emoji: bool,

    /// Windows: do not search the current directory first
    #[arg(long)]
    pub no_cwd: bool,

    /// Search this PATH-style list instead of $PATH
    #[arg(long, value_name = "PATH")]
    pub path: Option<String>,

    /// Diagnose PATH: duplicates, missing dirs, shadowed commands
    #[arg(long)]
    pub doctor: bool,

    /// Do not suggest similar names when nothing is found
    #[arg(long)]
    pub no_suggest: bool,

    /// No output at all, only the exit code
    #[arg(short, long)]
    pub quiet: bool,

    /// Generate shell completions and exit
    #[arg(long, value_name = "SHELL")]
    pub completions: Option<clap_complete::Shell>,
}
