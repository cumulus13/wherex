//! `--doctor`: diagnose the `PATH` environment variable.

use std::collections::{BTreeMap, HashMap};
use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use crate::cli::Cli;
use crate::fileinfo::display_path;
use crate::finder;
use crate::style::Style;

const MAX_SHADOWED: usize = 25;

/// Run the PATH diagnostics. Returns the process exit code (1 when issues were found).
pub fn run(cli: &Cli, style: &Style, out: &mut dyn Write) -> anyhow::Result<i32> {
    let raw: OsString = match &cli.path {
        Some(p) => OsString::from(p),
        None => env::var_os("PATH").unwrap_or_default(),
    };
    let pathext = finder::pathext();
    let entries: Vec<PathBuf> = if raw.is_empty() {
        Vec::new()
    } else {
        env::split_paths(&raw).collect()
    };

    writeln!(
        out,
        "{}{} {}",
        style.icon("🩺"),
        style.bold("PATH doctor"),
        style.dim(&format!("({} entries)", entries.len()))
    )?;

    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut names: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut issues = 0usize;

    for (i, entry) in entries.iter().enumerate() {
        let idx = i + 1;
        let shown = if entry.as_os_str().is_empty() {
            "<empty>".to_string()
        } else {
            display_path(entry)
        };
        let (icon, note): (&str, String) = if entry.as_os_str().is_empty() {
            issues += 1;
            (
                "⚠️",
                style.yellow("empty entry (means the current directory on Unix)"),
            )
        } else if !entry.exists() {
            issues += 1;
            ("❌", style.red("does not exist"))
        } else if !entry.is_dir() {
            issues += 1;
            ("❌", style.red("not a directory"))
        } else {
            let key = finder::dir_key(entry);
            if let Some(&first) = seen.get(&key) {
                issues += 1;
                ("🔁", style.yellow(&format!("duplicate of #{first}")))
            } else {
                seen.insert(key, idx);
                let exes = finder::list_executables(entry, &pathext);
                let count = exes.len();
                for p in exes {
                    if let Some(f) = p.file_name().and_then(|f| f.to_str()) {
                        let k = if cfg!(windows) {
                            f.to_lowercase()
                        } else {
                            f.to_string()
                        };
                        names.entry(k).or_default().push(p);
                    }
                }
                if entry.is_absolute() {
                    ("✅", style.dim(&format!("{count} executables")))
                } else {
                    issues += 1;
                    (
                        "⚠️",
                        style.yellow(&format!("relative entry, {count} executables")),
                    )
                }
            }
        };
        writeln!(
            out,
            "  {}{} {}  {}",
            style.icon(icon),
            style.dim(&format!("#{idx:<2}")),
            shown,
            note
        )?;
    }

    let shadowed: Vec<(&String, &Vec<PathBuf>)> =
        names.iter().filter(|(_, v)| v.len() > 1).collect();
    writeln!(out)?;
    writeln!(
        out,
        "{}{} {}",
        style.icon("🙈"),
        style.bold("Shadowed commands"),
        style.dim(&format!("({})", shadowed.len()))
    )?;
    for (name, paths) in shadowed.iter().take(MAX_SHADOWED) {
        let winner = style.path(&paths[0]);
        let others: Vec<String> = paths[1..].iter().map(|p| display_path(p)).collect();
        writeln!(
            out,
            "  {} {} {} {}",
            style.bold(name),
            style.dim("→ uses"),
            winner,
            style.dim(&format!("(shadows {})", others.join(", ")))
        )?;
    }
    if shadowed.len() > MAX_SHADOWED {
        writeln!(
            out,
            "  {}",
            style.dim(&format!("... and {} more", shadowed.len() - MAX_SHADOWED))
        )?;
    }

    writeln!(out)?;
    if issues == 0 {
        writeln!(
            out,
            "{}{}",
            style.icon("✨"),
            style.green("PATH looks healthy")
        )?;
        Ok(0)
    } else {
        writeln!(
            out,
            "{}{}",
            style.icon("🚧"),
            style.yellow(&format!("{issues} issue(s) found in PATH"))
        )?;
        Ok(1)
    }
}
