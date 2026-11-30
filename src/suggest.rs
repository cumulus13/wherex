//! "Did you mean ...?" suggestions for names that were not found.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::finder;

fn strip_pathext(name: &str, pathext: &[String]) -> String {
    let lower = name.to_lowercase();
    for e in pathext {
        if lower.ends_with(e.as_str()) {
            return name[..name.len() - e.len()].to_string();
        }
    }
    name.to_string()
}

/// Return up to `max` command names from `dirs` that look similar to `query`.
pub fn suggest(query: &str, dirs: &[PathBuf], pathext: &[String], max: usize) -> Vec<String> {
    let q = query.to_lowercase();
    let mut scored: Vec<(f64, String)> = Vec::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        for p in finder::list_executables(dir, pathext) {
            let Some(fname) = p.file_name().and_then(|f| f.to_str()) else {
                continue;
            };
            let name = strip_pathext(fname, pathext);
            let lname = name.to_lowercase();
            if lname == q || !seen.insert(lname.clone()) {
                continue;
            }
            let score = strsim::jaro_winkler(&q, &lname);
            // Damerau-Levenshtein counts a swap ("gti" -> "git") as a single edit.
            let close = strsim::damerau_levenshtein(&q, &lname) <= (q.chars().count() / 4).max(1);
            let prefix = q.chars().count() >= 3 && lname.starts_with(&q);
            if score >= 0.88 || close || prefix {
                scored.push((if prefix { score.max(0.9) } else { score }, name));
            }
        }
    }
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.into_iter().take(max).map(|(_, n)| n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_extensions() {
        let exts = vec![".exe".to_string()];
        assert_eq!(strip_pathext("Git.EXE", &exts), "Git");
        assert_eq!(strip_pathext("git", &exts), "git");
    }
}
