//! `bat`-style file preview with syntax highlighting and a hex dump for binaries.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use crate::fileinfo::{display_path, human_size, FileKind, Info};
use crate::style::Style;

/// Default highlighting theme.
pub const DEFAULT_THEME: &str = "base16-ocean.dark";
/// Maximum number of bytes read for a preview.
const MAX_READ: u64 = 2 * 1024 * 1024;

/// Preview options.
#[derive(Debug, Clone)]
pub struct PreviewOpts {
    /// Theme name.
    pub theme: String,
    /// Lines to show (0 = all).
    pub max_lines: usize,
    /// Show line numbers.
    pub line_numbers: bool,
    /// Draw the header/grid (off in plain mode).
    pub decorations: bool,
    /// Terminal width.
    pub width: usize,
    /// Hex dump binaries.
    pub hex: bool,
}

/// Names of the built-in themes.
#[cfg(feature = "preview")]
pub fn list_themes() -> Vec<String> {
    let mut v: Vec<String> = syntect::highlighting::ThemeSet::load_defaults()
        .themes
        .keys()
        .cloned()
        .collect();
    v.sort();
    v
}

/// Names of the built-in themes (preview feature disabled).
#[cfg(not(feature = "preview"))]
pub fn list_themes() -> Vec<String> {
    Vec::new()
}

#[cfg(feature = "preview")]
fn highlight_lines(path: &Path, lines: &[String], theme_name: &str) -> Vec<String> {
    use syntect::easy::HighlightLines;
    use syntect::highlighting::ThemeSet;
    use syntect::parsing::SyntaxSet;
    use syntect::util::as_24_bit_terminal_escaped;

    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    let Some(theme) = ts
        .themes
        .get(theme_name)
        .or_else(|| ts.themes.get(DEFAULT_THEME))
    else {
        return lines.to_vec();
    };
    let first = lines.first().map(|l| format!("{l}\n")).unwrap_or_default();
    let syntax = ss
        .find_syntax_for_file(path)
        .ok()
        .flatten()
        .or_else(|| ss.find_syntax_by_first_line(&first))
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let mut h = HighlightLines::new(syntax, theme);
    lines
        .iter()
        .map(|l| {
            let line = format!("{l}\n");
            match h.highlight_line(&line, &ss) {
                Ok(ranges) => {
                    let s = as_24_bit_terminal_escaped(&ranges, false);
                    format!("{}\x1b[0m", s.trim_end_matches('\n'))
                }
                Err(_) => l.clone(),
            }
        })
        .collect()
}

#[cfg(not(feature = "preview"))]
fn highlight_lines(_path: &Path, lines: &[String], _theme: &str) -> Vec<String> {
    lines.to_vec()
}

fn digits(mut n: usize) -> usize {
    let mut d = 1;
    while n >= 10 {
        n /= 10;
        d += 1;
    }
    d
}

fn note(style: &Style, opts: &PreviewOpts, msg: &str, out: &mut dyn Write) -> io::Result<()> {
    if opts.decorations {
        writeln!(out, "  {}{}", style.icon("💤"), style.dim(msg))
    } else {
        writeln!(out, "{msg}")
    }
}

/// Render a preview of `path` to `out`.
pub fn render(
    path: &Path,
    info: &Info,
    opts: &PreviewOpts,
    style: &Style,
    out: &mut dyn Write,
) -> io::Result<()> {
    match &info.kind {
        FileKind::Directory => note(style, opts, "directory: no preview", out),
        FileKind::Compressed => note(
            style,
            opts,
            &format!(
                "compressed file ({}): preview skipped",
                human_size(info.size)
            ),
            out,
        ),
        k if k.is_binary() => {
            if opts.hex {
                hexdump(path, opts, style, out)
            } else {
                note(
                    style,
                    opts,
                    &format!(
                        "binary file ({}, {}): use --hex to dump",
                        k.label(),
                        human_size(info.size)
                    ),
                    out,
                )
            }
        }
        FileKind::Unknown => note(style, opts, "unreadable file: no preview", out),
        _ => render_text(path, opts, style, out),
    }
}

fn render_text(
    path: &Path,
    opts: &PreviewOpts,
    style: &Style,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut buf = Vec::new();
    File::open(path)?.take(MAX_READ).read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let total = all.len();
    let shown = if opts.max_lines == 0 {
        total
    } else {
        total.min(opts.max_lines)
    };
    let lines: Vec<String> = all[..shown]
        .iter()
        .map(|l| l.trim_end_matches(['\r', '\n']).replace('\t', "    "))
        .collect();
    let rendered = if style.color {
        highlight_lines(path, &lines, &opts.theme)
    } else {
        lines
    };

    if !opts.decorations {
        for l in &rendered {
            writeln!(out, "{l}")?;
        }
        return Ok(());
    }

    let width = opts.width.max(30);
    let grid = opts.line_numbers;
    let num_w = digits(shown.max(1)).max(3);
    let left = num_w + 2;
    let rule = |joint: &str| -> String {
        if grid {
            format!(
                "{}{}{}",
                "─".repeat(left),
                joint,
                "─".repeat(width.saturating_sub(left + 1))
            )
        } else {
            "─".repeat(width)
        }
    };

    writeln!(out, "{}", style.dim(&rule("┬")))?;
    let title = format!(
        "{}File: {}",
        style.icon("📄"),
        style.bold(&display_path(path))
    );
    if grid {
        writeln!(out, "{}{} {}", " ".repeat(left), style.dim("│"), title)?;
    } else {
        writeln!(out, " {title}")?;
    }
    writeln!(out, "{}", style.dim(&rule("┼")))?;

    for (i, l) in rendered.iter().enumerate() {
        if grid {
            writeln!(
                out,
                " {} {} {}",
                style.dim(&format!("{:>num_w$}", i + 1)),
                style.dim("│"),
                l
            )?;
        } else {
            writeln!(out, " {l}")?;
        }
    }
    if shown < total {
        let more = format!("… {} more line(s), use -n 0 to show all", total - shown);
        if grid {
            writeln!(
                out,
                " {} {} {}",
                style.dim(&format!("{:>num_w$}", "⋮")),
                style.dim("│"),
                style.dim(&more)
            )?;
        } else {
            writeln!(out, " {}", style.dim(&more))?;
        }
    }
    writeln!(out, "{}", style.dim(&rule("┴")))
}

fn hexdump(path: &Path, opts: &PreviewOpts, style: &Style, out: &mut dyn Write) -> io::Result<()> {
    let limit: u64 = if opts.max_lines == 0 {
        64 * 1024
    } else {
        (opts.max_lines * 16) as u64
    };
    let mut buf = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut buf)?;
    for (i, chunk) in buf.chunks(16).enumerate() {
        let mut hex = String::new();
        for (j, b) in chunk.iter().enumerate() {
            if j == 8 {
                hex.push(' ');
            }
            let cell = format!("{b:02x}");
            let painted = if *b == 0 {
                style.dim(&cell)
            } else if b.is_ascii_graphic() || *b == b' ' {
                style.green(&cell)
            } else {
                style.yellow(&cell)
            };
            hex.push_str(&painted);
            hex.push(' ');
        }
        for j in chunk.len()..16 {
            if j == 8 {
                hex.push(' ');
            }
            hex.push_str("   ");
        }
        let ascii: String = chunk
            .iter()
            .map(|&b| {
                if b.is_ascii_graphic() || b == b' ' {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();
        writeln!(
            out,
            "  {} {} │{}│",
            style.dim(&format!("{:08x}", i * 16)),
            hex,
            ascii
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_count() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(9), 1);
        assert_eq!(digits(10), 2);
        assert_eq!(digits(12345), 5);
    }
}
