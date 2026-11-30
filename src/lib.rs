//! # wherex
//!
//! A supercharged `where` (Windows) / `whereis` / `which -a` (Unix) written in Rust.
//!
//! * Finds commands in `PATH` (honours `PATHEXT` on Windows), supports glob patterns.
//! * `whereis` mode: binaries, man pages and sources.
//! * `bat`-style, syntax-highlighted preview of scripts (`--preview`).
//! * Pipe friendly: reads names from stdin, plain output when piped, `--json`, `--null`.
//! * Colors and emoji on interactive terminals, automatically disabled in pipes.
//! * `--doctor` diagnoses your `PATH` (duplicates, dead entries, shadowed commands).
//!
//! The crate is primarily a binary; the modules are exposed for reuse and for docs.rs.
//!
//! ```no_run
//! use wherex::finder;
//!
//! let dirs = finder::path_dirs(None, true);
//! let exts = finder::pathext();
//! for hit in finder::find_executables("git", &dirs, &exts, false) {
//!     println!("{}", hit.display());
//! }
//! ```

#![forbid(unsafe_code)]

mod app;
pub mod cli;
pub mod doctor;
pub mod fileinfo;
pub mod finder;
pub mod preview;
pub mod style;
pub mod suggest;

pub use app::run;
