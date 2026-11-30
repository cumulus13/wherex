# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-11-29

### Added
- `where` / `which -a` style lookup in `PATH` (with `PATHEXT` and current-directory-first on Windows).
- `whereis` mode (`-w`, `-b`, `-m`, `-s`): binaries, man pages and sources.
- `bat`-style preview (`-p`): syntax highlighting, line numbers, grid, themes, hex dump for binaries.
- Pipe support: names from stdin, plain output when piped, `--json`, `-0/--null`.
- Colors and emoji with `--color`, `--no-emoji`, `NO_COLOR`, `WHEREX_NO_EMOJI`.
- Shadowed command detection, file type / size / permissions / mtime (`-l`), symlink resolution (`-L`).
- Glob patterns, "did you mean" suggestions, `--doctor` PATH diagnostics, shell completions.
- Release builds for Windows, Linux (glibc/musl, ARM, RISC-V, ...), macOS, FreeBSD and Android/Termux.

[0.1.0]: https://github.com/cumulus13/wherex/releases/tag/v0.1.0
