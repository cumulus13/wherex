//! Colors and emoji helpers.

use std::path::Path;

use crate::fileinfo::display_path;

/// Output styling switches.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Emit ANSI colors.
    pub color: bool,
    /// Emit emoji icons.
    pub emoji: bool,
}

impl Style {
    /// Create a style.
    pub fn new(color: bool, emoji: bool) -> Self {
        Self { color, emoji }
    }

    fn paint(&self, code: &str, s: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }

    /// Bold text.
    pub fn bold(&self, s: &str) -> String {
        self.paint("1", s)
    }
    /// Dim text.
    pub fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }
    /// Red text.
    pub fn red(&self, s: &str) -> String {
        self.paint("31", s)
    }
    /// Green text.
    pub fn green(&self, s: &str) -> String {
        self.paint("32", s)
    }
    /// Yellow text.
    pub fn yellow(&self, s: &str) -> String {
        self.paint("33", s)
    }
    /// Cyan text.
    pub fn cyan(&self, s: &str) -> String {
        self.paint("36", s)
    }

    /// Emoji followed by a space, or an empty string when emoji are disabled.
    pub fn icon(&self, emoji: &str) -> String {
        if self.emoji {
            format!("{emoji} ")
        } else {
            String::new()
        }
    }

    /// Colorize a path: muted directory part, bold green file name.
    pub fn path(&self, p: &Path) -> String {
        let s = display_path(p);
        if !self.color {
            return s;
        }
        match s.rfind(['/', '\\']) {
            Some(i) => format!(
                "{}{}",
                self.paint("38;5;110", &s[..=i]),
                self.paint("1;38;5;114", &s[i + 1..])
            ),
            None => self.paint("1;38;5;114", &s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_color_is_identity() {
        let s = Style::new(false, false);
        assert_eq!(s.bold("x"), "x");
        assert_eq!(s.icon("🔎"), "");
    }

    #[test]
    fn color_wraps() {
        let s = Style::new(true, true);
        assert!(s.red("x").starts_with("\x1b[31m"));
        assert_eq!(s.icon("🔎"), "🔎 ");
    }
}
