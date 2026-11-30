//! File inspection: type sniffing, size, permissions, timestamps.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

/// Detected kind of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "detail", rename_all = "lowercase")]
pub enum FileKind {
    /// Linux/BSD/Android executable.
    Elf,
    /// Windows PE executable.
    Pe,
    /// macOS Mach-O executable.
    MachO,
    /// Script with a shebang; holds the interpreter line.
    Script(String),
    /// Plain text.
    Text,
    /// gzip/bzip2/xz/zip.
    Compressed,
    /// Other binary data.
    Binary,
    /// A directory.
    Directory,
    /// Unreadable or unknown.
    Unknown,
}

impl FileKind {
    /// Emoji representing the kind.
    pub fn emoji(&self) -> &'static str {
        match self {
            FileKind::Elf => "🐧",
            FileKind::Pe => "🪟",
            FileKind::MachO => "🍎",
            FileKind::Script(_) => "📜",
            FileKind::Text => "📄",
            FileKind::Compressed => "🗜️",
            FileKind::Binary => "🧱",
            FileKind::Directory => "📁",
            FileKind::Unknown => "❔",
        }
    }

    /// Human readable label.
    pub fn label(&self) -> String {
        match self {
            FileKind::Elf => "ELF executable".into(),
            FileKind::Pe => "Windows PE executable".into(),
            FileKind::MachO => "Mach-O executable".into(),
            FileKind::Script(i) if i.is_empty() => "script".into(),
            FileKind::Script(i) => format!("script (#!{i})"),
            FileKind::Text => "text".into(),
            FileKind::Compressed => "compressed".into(),
            FileKind::Binary => "binary".into(),
            FileKind::Directory => "directory".into(),
            FileKind::Unknown => "unknown".into(),
        }
    }

    /// True for kinds that cannot be previewed as text.
    pub fn is_binary(&self) -> bool {
        matches!(
            self,
            FileKind::Elf | FileKind::Pe | FileKind::MachO | FileKind::Binary
        )
    }
}

/// Metadata about a file.
#[derive(Debug, Clone, Serialize)]
pub struct Info {
    /// Detected kind.
    pub kind: FileKind,
    /// Size in bytes.
    pub size: u64,
    /// Modification time, UTC (`YYYY-MM-DD HH:MM:SS`).
    pub modified: Option<String>,
    /// Unix permission string such as `rwxr-xr-x`.
    pub mode: Option<String>,
    /// Target of the symlink, when the path is a symlink.
    pub symlink_target: Option<String>,
}

/// Inspect a path.
pub fn inspect(path: &Path) -> Info {
    let is_link = fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    let symlink_target = if is_link {
        fs::read_link(path).ok().map(|p| p.display().to_string())
    } else {
        None
    };
    let md = fs::metadata(path).ok();
    let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified = md
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| fmt_utc(d.as_secs() as i64));
    let mode = md.as_ref().and_then(mode_string);
    let kind = match &md {
        Some(m) if m.is_dir() => FileKind::Directory,
        Some(_) => sniff(path),
        None => FileKind::Unknown,
    };
    Info {
        kind,
        size,
        modified,
        mode,
        symlink_target,
    }
}

fn sniff(path: &Path) -> FileKind {
    let mut buf = [0u8; 512];
    let n = match File::open(path).and_then(|mut f| f.read(&mut buf)) {
        Ok(n) => n,
        Err(_) => return FileKind::Unknown,
    };
    let b = &buf[..n];
    if b.starts_with(b"#!") {
        let line = b[2..].split(|&c| c == b'\n').next().unwrap_or_default();
        return FileKind::Script(String::from_utf8_lossy(line).trim().to_string());
    }
    if b.starts_with(b"\x7fELF") {
        FileKind::Elf
    } else if b.starts_with(b"MZ") {
        FileKind::Pe
    } else if is_macho(b) {
        FileKind::MachO
    } else if b.starts_with(&[0x1f, 0x8b])
        || b.starts_with(b"BZh")
        || b.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0])
        || b.starts_with(b"PK\x03\x04")
    {
        FileKind::Compressed
    } else if b.contains(&0) {
        FileKind::Binary
    } else {
        FileKind::Text
    }
}

fn is_macho(b: &[u8]) -> bool {
    const MAGICS: [[u8; 4]; 5] = [
        [0xfe, 0xed, 0xfa, 0xce],
        [0xfe, 0xed, 0xfa, 0xcf],
        [0xce, 0xfa, 0xed, 0xfe],
        [0xcf, 0xfa, 0xed, 0xfe],
        [0xca, 0xfe, 0xba, 0xbe],
    ];
    b.len() >= 4 && MAGICS.iter().any(|m| b[..4] == m[..])
}

#[cfg(unix)]
fn mode_string(m: &fs::Metadata) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = m.permissions().mode();
    let mut s = String::with_capacity(9);
    for shift in [6u32, 3, 0] {
        let bits = (mode >> shift) & 7;
        s.push(if bits & 4 != 0 { 'r' } else { '-' });
        s.push(if bits & 2 != 0 { 'w' } else { '-' });
        s.push(if bits & 1 != 0 { 'x' } else { '-' });
    }
    Some(s)
}

#[cfg(not(unix))]
fn mode_string(m: &fs::Metadata) -> Option<String> {
    Some(if m.permissions().readonly() {
        "read-only".to_string()
    } else {
        "read-write".to_string()
    })
}

/// Format a Unix timestamp as `YYYY-MM-DD HH:MM:SS` (UTC).
pub fn fmt_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (h, m, s) = (rem / 3600, rem % 3600 / 60, rem % 60);
    // Howard Hinnant's civil-from-days algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mth <= 2 { y + 1 } else { y };
    format!("{y:04}-{mth:02}-{d:02} {h:02}:{m:02}:{s:02}")
}

/// Human readable size (`1.5 MB`).
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// Path as a display string, without the Windows `\\?\` verbatim prefix.
pub fn display_path(p: &Path) -> String {
    let s = p.display().to_string();
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        if !rest.starts_with("UNC\\") {
            return rest.to_string();
        }
    }
    s
}

/// Canonicalize a path and strip the Windows verbatim prefix.
pub fn resolve(p: &Path) -> PathBuf {
    match fs::canonicalize(p) {
        Ok(c) => PathBuf::from(display_path(&c)),
        Err(_) => p.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_formatting() {
        assert_eq!(fmt_utc(0), "1970-01-01 00:00:00");
        assert_eq!(fmt_utc(1_700_000_000), "2023-11-14 22:13:20");
    }

    #[test]
    fn sizes() {
        assert_eq!(human_size(12), "12 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn magic_detection() {
        assert!(is_macho(&[0xcf, 0xfa, 0xed, 0xfe, 0, 0]));
        assert!(!is_macho(b"abcd"));
    }
}
