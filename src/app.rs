//! Application logic: argument handling, searching and rendering.

use std::collections::HashSet;
use std::env;
use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use clap_version_flag::colorful_version;
use serde::Serialize;

use crate::cli::{Cli, ColorWhen};
use crate::doctor;
use crate::fileinfo::{self, display_path, human_size, Info};
use crate::finder::{self, Category, Found, Kinds};
use crate::preview::{self, PreviewOpts};
use crate::style::Style;
use crate::suggest;

struct Entry {
    found: Found,
    info: Option<Info>,
    active: bool,
}

struct QueryResult {
    query: String,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
struct JsonQuery<'a> {
    query: &'a str,
    found: bool,
    matches: Vec<JsonMatch>,
}

#[derive(Serialize)]
struct JsonMatch {
    path: String,
    category: Category,
    active: bool,
    #[serde(flatten)]
    info: Option<Info>,
}

/// Run the program and return the process exit code.
///
/// * `0` everything found
/// * `1` at least one name was not found (or `--doctor` found issues)
/// * `2` usage or I/O error
pub fn run() -> i32 {
    #[cfg(windows)]
    {
        let _ = enable_ansi_support::enable_ansi_support();
    }
    match real_main() {
        Ok(code) => code,
        Err(e) => {
            if let Some(ioe) = e.downcast_ref::<io::Error>() {
                if ioe.kind() == io::ErrorKind::BrokenPipe {
                    return 0;
                }
            }
            eprintln!("wherex: error: {e:#}");
            2
        }
    }
}

fn read_names_from_stdin(names: &mut Vec<String>) -> Result<()> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    for tok in buf.split_whitespace() {
        let t = tok.trim_matches(|c| c == '"' || c == '\'' || c == ',');
        if !t.is_empty() {
            names.push(t.to_string());
        }
    }
    Ok(())
}

fn real_main() -> Result<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && (args[1] == "-V" || args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }
    let mut cli = Cli::parse();
    if cli.full {
        cli.lines = 0;
    }

    if let Some(shell) = cli.completions {
        let mut cmd = Cli::command();
        clap_complete::generate(shell, &mut cmd, "wherex", &mut io::stdout());
        return Ok(0);
    }
    if cli.list_themes {
        for t in preview::list_themes() {
            println!("{t}");
        }
        return Ok(0);
    }

    let stdout_tty = io::stdout().is_terminal();
    let color = match cli.color {
        ColorWhen::Always => true,
        ColorWhen::Never => false,
        ColorWhen::Auto => {
            stdout_tty
                && env::var_os("NO_COLOR").is_none()
                && env::var("TERM").map(|t| t != "dumb").unwrap_or(true)
        }
    };
    let pretty =
        !cli.plain && !cli.json && !cli.null && (stdout_tty || cli.color == ColorWhen::Always);
    let emoji = pretty && !cli.no_emoji && env::var_os("WHEREX_NO_EMOJI").is_none();
    let style = Style::new(color, emoji);

    let stdout = io::stdout();
    let mut out = stdout.lock();

    if cli.doctor {
        let code = doctor::run(&cli, &style, &mut out)?;
        out.flush()?;
        return Ok(code);
    }

    // Collect names: arguments, plus stdin when `-` is given or when piped with no args.
    let mut names = cli.names.clone();
    let wants_stdin =
        names.iter().any(|n| n == "-") || (names.is_empty() && !io::stdin().is_terminal());
    if wants_stdin {
        names.retain(|n| n != "-");
        read_names_from_stdin(&mut names)?;
    }
    let mut uniq = HashSet::new();
    names.retain(|n| uniq.insert(n.clone()));
    if names.is_empty() {
        Cli::command().print_help()?;
        println!();
        return Ok(2);
    }

    let pathext = finder::pathext();
    let dirs = finder::path_dirs(cli.path.as_deref(), !cli.no_cwd);
    let any_kind = cli.bin || cli.man || cli.src;
    let whereis_mode = cli.whereis || any_kind;
    let kinds = Kinds {
        bin: !any_kind || cli.bin,
        man: !any_kind || cli.man,
        src: !any_kind || cli.src,
    };
    let want_info = cli.long || cli.json || cli.preview;

    let mut results: Vec<QueryResult> = Vec::new();
    for q in &names {
        let found: Vec<Found> = if whereis_mode {
            finder::whereis(q, kinds, &dirs, &pathext)
        } else {
            finder::find_executables(q, &dirs, &pathext, cli.first)
                .into_iter()
                .map(|path| Found {
                    path,
                    category: Category::Bin,
                })
                .collect()
        };
        let mut bin_seen = 0usize;
        let entries = found
            .into_iter()
            .map(|mut f| {
                let info = want_info.then(|| fileinfo::inspect(&f.path));
                let active = f.category == Category::Bin && bin_seen == 0;
                if f.category == Category::Bin {
                    bin_seen += 1;
                }
                if cli.resolve {
                    f.path = fileinfo::resolve(&f.path);
                }
                Entry {
                    found: f,
                    info,
                    active,
                }
            })
            .collect();
        results.push(QueryResult {
            query: q.clone(),
            entries,
        });
    }

    let missing = results.iter().filter(|r| r.entries.is_empty()).count();

    if !cli.quiet {
        let opts = PreviewOpts {
            theme: cli
                .theme
                .clone()
                .or_else(|| env::var("WHEREX_THEME").ok())
                .unwrap_or_else(|| preview::DEFAULT_THEME.to_string()),
            max_lines: cli.lines,
            line_numbers: !cli.no_numbers,
            decorations: pretty,
            width: terminal_size::terminal_size()
                .map(|(w, _)| w.0 as usize)
                .unwrap_or(100),
            hex: cli.hex,
        };
        if cli.json {
            write_json(&mut out, &results)?;
        } else if cli.null {
            for r in &results {
                for e in &r.entries {
                    out.write_all(display_path(&e.found.path).as_bytes())?;
                    out.write_all(&[0])?;
                }
            }
        } else if pretty {
            write_pretty(&mut out, &results, &cli, &style, &opts, whereis_mode)?;
        } else {
            write_plain(&mut out, &results, &cli, &style, &opts, whereis_mode)?;
        }
        out.flush()?;

        for r in results.iter().filter(|r| r.entries.is_empty()) {
            report_missing(
                &cli,
                &style,
                pretty,
                &r.query,
                &dirs,
                &pathext,
                whereis_mode,
            );
        }
    }

    Ok(if missing > 0 { 1 } else { 0 })
}

fn report_missing(
    cli: &Cli,
    style: &Style,
    pretty: bool,
    query: &str,
    dirs: &[PathBuf],
    pathext: &[String],
    whereis_mode: bool,
) {
    let place = if whereis_mode { "" } else { " in PATH" };
    if pretty {
        eprintln!(
            "  {}{} {}",
            style.icon("❌"),
            style.red(query),
            style.dim(&format!("not found{place}"))
        );
    } else {
        eprintln!("wherex: '{query}' not found{place}");
    }
    if cli.no_suggest || finder::is_glob(query) {
        return;
    }
    let hints = suggest::suggest(query, dirs, pathext, 3);
    if hints.is_empty() {
        return;
    }
    if pretty {
        eprintln!(
            "  {}{}",
            style.icon("💡"),
            style.yellow(&format!("did you mean: {}?", hints.join(", ")))
        );
    } else {
        eprintln!("wherex: did you mean: {}?", hints.join(", "));
    }
}

fn write_json(out: &mut dyn Write, results: &[QueryResult]) -> Result<()> {
    let payload: Vec<JsonQuery> = results
        .iter()
        .map(|r| JsonQuery {
            query: &r.query,
            found: !r.entries.is_empty(),
            matches: r
                .entries
                .iter()
                .map(|e| JsonMatch {
                    path: display_path(&e.found.path),
                    category: e.found.category,
                    active: e.active,
                    info: e.info.clone(),
                })
                .collect(),
        })
        .collect();
    serde_json::to_writer_pretty(&mut *out, &payload)?;
    writeln!(out)?;
    Ok(())
}

fn info_line(style: &Style, info: &Info) -> String {
    let mut parts = vec![format!(
        "{}{}",
        style.icon(info.kind.emoji()),
        info.kind.label()
    )];
    parts.push(human_size(info.size));
    if let Some(m) = &info.mode {
        parts.push(m.clone());
    }
    if let Some(t) = &info.modified {
        parts.push(format!("{t} UTC"));
    }
    style.dim(&parts.join("  ·  "))
}

fn write_pretty(
    out: &mut dyn Write,
    results: &[QueryResult],
    cli: &Cli,
    style: &Style,
    opts: &PreviewOpts,
    whereis_mode: bool,
) -> Result<()> {
    let multi = results.len() > 1;
    for (group, r) in results.iter().filter(|r| !r.entries.is_empty()).enumerate() {
        if multi || whereis_mode {
            if group > 0 {
                writeln!(out)?;
            }
            writeln!(
                out,
                "{}{} {}",
                style.icon("🔎"),
                style.bold(&r.query),
                style.dim(&format!("({})", r.entries.len()))
            )?;
        }
        for e in &r.entries {
            let marker = match e.found.category {
                Category::Bin if e.active => style.icon("✅"),
                Category::Bin => style.icon("🙈"),
                Category::Man => style.icon("📖"),
                Category::Src => style.icon("📦"),
            };
            // Category labels are all three letters, so alignment is automatic.
            let label = if whereis_mode {
                format!("{} ", style.dim(e.found.category.label()))
            } else {
                String::new()
            };
            let shadow = if e.found.category == Category::Bin && !e.active {
                format!(" {}", style.dim("(shadowed)"))
            } else {
                String::new()
            };
            writeln!(
                out,
                "  {}{}{}{}",
                marker,
                label,
                style.path(&e.found.path),
                shadow
            )?;
            if cli.long {
                if let Some(info) = &e.info {
                    writeln!(out, "     {}", info_line(style, info))?;
                    if let Some(t) = &info.symlink_target {
                        writeln!(
                            out,
                            "     {}{}",
                            style.icon("🔗"),
                            style.dim(&format!("→ {t}"))
                        )?;
                    }
                }
            }
            if cli.preview {
                if let Some(info) = &e.info {
                    preview::render(&e.found.path, info, opts, style, out)?;
                    writeln!(out)?;
                }
            }
        }
    }
    Ok(())
}

fn write_plain(
    out: &mut dyn Write,
    results: &[QueryResult],
    cli: &Cli,
    style: &Style,
    opts: &PreviewOpts,
    whereis_mode: bool,
) -> Result<()> {
    for r in results {
        if whereis_mode {
            let paths: Vec<String> = r
                .entries
                .iter()
                .map(|e| style.path(&e.found.path))
                .collect();
            if paths.is_empty() {
                writeln!(out, "{}:", r.query)?;
            } else {
                writeln!(out, "{}: {}", r.query, paths.join(" "))?;
            }
            continue;
        }
        for e in &r.entries {
            match (&e.info, cli.long) {
                (Some(i), true) => writeln!(
                    out,
                    "{}\t{}\t{}\t{}\t{}",
                    style.path(&e.found.path),
                    i.kind.label(),
                    i.size,
                    i.mode.as_deref().unwrap_or("-"),
                    i.modified.as_deref().unwrap_or("-")
                )?,
                _ => writeln!(out, "{}", style.path(&e.found.path))?,
            }
            if cli.preview {
                if let Some(info) = &e.info {
                    preview::render(&e.found.path, info, opts, style, out)?;
                }
            }
        }
    }
    Ok(())
}
