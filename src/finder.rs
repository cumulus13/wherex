//! Locating files: `PATH` search, glob matching and `whereis`-style lookups.

use std::collections::HashSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobMatcher};
use serde::Serialize;

/// What kind of thing was found (whereis mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    /// An executable.
    Bin,
    /// A manual page.
    Man,
    /// A source directory.
    Src,
}

impl Category {
    /// Short label.
    pub fn label(self) -> &'static str {
        match self {
            Category::Bin => "bin",
            Category::Man => "man",
            Category::Src => "src",
        }
    }
}

/// A search hit.
#[derive(Debug, Clone)]
pub struct Found {
    /// Location.
    pub path: PathBuf,
    /// Category.
    pub category: Category,
}

/// Which categories a whereis lookup should include.
#[derive(Debug, Clone, Copy)]
pub struct Kinds {
    /// Search binaries.
    pub bin: bool,
    /// Search man pages.
    pub man: bool,
    /// Search sources.
    pub src: bool,
}

/// Extensions from `PATHEXT` (lowercase, with dot). Empty on non-Windows.
pub fn pathext() -> Vec<String> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let raw = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    raw.split(';')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = s.to_lowercase();
            if s.starts_with('.') {
                s
            } else {
                format!(".{s}")
            }
        })
        .collect()
}

/// Directories to search: `PATH` (or `custom`), absolute and de-duplicated.
/// On Windows the current directory comes first, like the native `where`.
pub fn path_dirs(custom: Option<&str>, include_cwd: bool) -> Vec<PathBuf> {
    let raw: OsString = match custom {
        Some(s) => OsString::from(s),
        None => env::var_os("PATH").unwrap_or_default(),
    };
    let mut dirs = Vec::new();
    if cfg!(windows) && include_cwd {
        if let Ok(cwd) = env::current_dir() {
            dirs.push(cwd);
        }
    }
    dirs.extend(
        env::split_paths(&raw)
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| std::path::absolute(&p).unwrap_or(p)),
    );
    dedup_dirs(dirs)
}

/// Remove duplicate directories (also those that are symlink aliases), keeping order.
pub fn dedup_dirs(dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for d in dirs {
        if seen.insert(dir_key(&d)) {
            out.push(d);
        }
    }
    out
}

/// Normalized identity of a directory, used to detect duplicates.
pub fn dir_key(p: &Path) -> String {
    match fs::canonicalize(p) {
        Ok(c) => norm(&c.to_string_lossy()),
        Err(_) => norm(&p.to_string_lossy()),
    }
}

fn norm(s: &str) -> String {
    let mut s = s.to_string();
    while s.len() > 1 && (s.ends_with('/') || s.ends_with('\\')) {
        s.pop();
    }
    if cfg!(windows) {
        s = s.to_lowercase().replace('/', "\\");
    }
    s
}

/// True if the string contains glob metacharacters.
pub fn is_glob(s: &str) -> bool {
    s.contains(['*', '?', '['])
}

#[cfg(unix)]
fn is_exec_file(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_exec_file(p: &Path) -> bool {
    fs::metadata(p).map(|m| m.is_file()).unwrap_or(false)
}

fn has_exec_ext(p: &Path, pathext: &[String]) -> bool {
    if pathext.is_empty() {
        return true;
    }
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| pathext.contains(&format!(".{}", e.to_lowercase())))
        .unwrap_or(false)
}

fn candidates(query: &str, pathext: &[String]) -> Vec<String> {
    if pathext.is_empty() {
        return vec![query.to_string()];
    }
    let lower = query.to_lowercase();
    let mut c = Vec::new();
    if pathext.iter().any(|e| lower.ends_with(e.as_str())) || query.contains('.') {
        c.push(query.to_string());
    }
    for e in pathext {
        c.push(format!("{query}{e}"));
    }
    c
}

fn build_glob(pat: &str) -> Option<GlobMatcher> {
    GlobBuilder::new(pat)
        .case_insensitive(cfg!(windows))
        .build()
        .ok()
        .map(|g| g.compile_matcher())
}

/// Executable files directly inside `dir`, sorted by path.
pub fn list_executables(dir: &Path, pathext: &[String]) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| is_exec_file(p) && has_exec_ext(p, pathext))
        .collect();
    v.sort();
    v
}

/// Find executables named `query` (or matching the glob) inside `dirs`.
pub fn find_executables(
    query: &str,
    dirs: &[PathBuf],
    pathext: &[String],
    first_only: bool,
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut push = |p: PathBuf, out: &mut Vec<PathBuf>| -> bool {
        if seen.insert(p.clone()) {
            out.push(p);
        }
        first_only
    };

    if is_glob(query) {
        let Some(matcher) = build_glob(query) else {
            return out;
        };
        let explicit_ext = query.contains('.');
        for dir in dirs {
            let Ok(rd) = fs::read_dir(dir) else { continue };
            let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            entries.sort();
            for p in entries {
                let Some(name) = p.file_name().and_then(|f| f.to_str()) else {
                    continue;
                };
                if !matcher.is_match(name) || !is_exec_file(&p) {
                    continue;
                }
                if !explicit_ext && !has_exec_ext(&p, pathext) {
                    continue;
                }
                if push(p, &mut out) {
                    return out;
                }
            }
        }
    } else {
        for dir in dirs {
            for cand in candidates(query, pathext) {
                let p = dir.join(&cand);
                if is_exec_file(&p) && push(p, &mut out) {
                    return out;
                }
            }
        }
    }
    out
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn std_bin_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if cfg!(unix) {
        for d in [
            "/bin",
            "/sbin",
            "/usr/bin",
            "/usr/sbin",
            "/usr/local/bin",
            "/usr/local/sbin",
            "/opt/bin",
            "/opt/local/bin",
            "/snap/bin",
        ] {
            v.push(d.into());
        }
    }
    if let Some(prefix) = env::var_os("PREFIX") {
        v.push(PathBuf::from(prefix).join("bin")); // Termux
    }
    if let Some(h) = home_dir() {
        v.push(h.join(".cargo").join("bin"));
        v.push(h.join(".local").join("bin"));
    }
    v
}

fn man_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(mp) = env::var_os("MANPATH") {
        v.extend(env::split_paths(&mp).filter(|p| !p.as_os_str().is_empty()));
    }
    for d in [
        "/usr/share/man",
        "/usr/local/share/man",
        "/usr/man",
        "/opt/man",
        "/opt/local/share/man",
    ] {
        v.push(d.into());
    }
    if let Some(prefix) = env::var_os("PREFIX") {
        v.push(PathBuf::from(prefix).join("share").join("man"));
    }
    dedup_dirs(v)
}

fn src_dirs() -> Vec<PathBuf> {
    dedup_dirs(vec!["/usr/src".into(), "/usr/local/src".into()])
}

fn find_man(name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for base in man_dirs() {
        let Ok(sections) = fs::read_dir(&base) else {
            continue;
        };
        for sec in sections.flatten() {
            let sp = sec.path();
            if !sec.file_name().to_string_lossy().starts_with("man") || !sp.is_dir() {
                continue;
            }
            let Ok(files) = fs::read_dir(&sp) else {
                continue;
            };
            for f in files.flatten() {
                let fname = f.file_name().to_string_lossy().to_string();
                if is_man_page_of(&fname, name) {
                    out.push(f.path());
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// `git.1.gz` is a man page of `git`; `git-log.1` is not.
fn is_man_page_of(file_name: &str, name: &str) -> bool {
    file_name
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('.'))
        .and_then(|rest| rest.chars().next())
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
}

fn find_src(name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for base in src_dirs() {
        let Ok(rd) = fs::read_dir(&base) else {
            continue;
        };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_string();
            let versioned = fname
                .strip_prefix(name)
                .and_then(|r| r.strip_prefix('-'))
                .and_then(|r| r.chars().next())
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false);
            if fname == name || versioned {
                out.push(e.path());
            }
        }
    }
    out.sort();
    out
}

/// `whereis`-style lookup: binaries (PATH + standard dirs), man pages, sources.
pub fn whereis(name: &str, kinds: Kinds, path_dirs: &[PathBuf], pathext: &[String]) -> Vec<Found> {
    let mut out = Vec::new();
    if kinds.bin {
        let mut dirs = path_dirs.to_vec();
        dirs.extend(std_bin_dirs());
        let dirs = dedup_dirs(dirs);
        out.extend(
            find_executables(name, &dirs, pathext, false)
                .into_iter()
                .map(|path| Found {
                    path,
                    category: Category::Bin,
                }),
        );
    }
    if kinds.man {
        out.extend(find_man(name).into_iter().map(|path| Found {
            path,
            category: Category::Man,
        }));
    }
    if kinds.src {
        out.extend(find_src(name).into_iter().map(|path| Found {
            path,
            category: Category::Src,
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_detection() {
        assert!(is_glob("py*"));
        assert!(is_glob("a?c"));
        assert!(!is_glob("python"));
    }

    #[test]
    fn man_page_names() {
        assert!(is_man_page_of("git.1.gz", "git"));
        assert!(is_man_page_of("ls.1", "ls"));
        assert!(!is_man_page_of("git-log.1.gz", "git"));
        assert!(!is_man_page_of("gitk.1", "git"));
    }

    #[test]
    fn candidates_unix_like() {
        assert_eq!(candidates("git", &[]), vec!["git".to_string()]);
    }

    #[test]
    fn candidates_windows_like() {
        let exts = vec![".exe".to_string(), ".bat".to_string()];
        assert_eq!(candidates("foo", &exts), vec!["foo.exe", "foo.bat"]);
        assert_eq!(
            candidates("foo.EXE", &exts),
            vec!["foo.EXE", "foo.EXE.exe", "foo.EXE.bat"]
        );
    }

    #[test]
    fn dedup_keeps_order() {
        let d = dedup_dirs(vec![
            "/nonexistent-a".into(),
            "/nonexistent-b".into(),
            "/nonexistent-a/".into(),
        ]);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0], PathBuf::from("/nonexistent-a"));
    }
}
