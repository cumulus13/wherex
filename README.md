<div align="center">

# 🔎 wherex

**A supercharged `where` / `whereis` / `which` — written in Rust.**

Find commands in `PATH` with colors, emoji, `bat`-style syntax-highlighted previews,
pipe support, JSON output and a built-in `PATH` doctor.
One tiny static binary for **Windows, Linux, macOS, FreeBSD and Termux (Android armv7l/aarch64)**.

[![CI](https://github.com/cumulus13/wherex/actions/workflows/ci.yml/badge.svg)](https://github.com/cumulus13/wherex/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/wherex.svg)](https://crates.io/crates/wherex)
[![docs.rs](https://img.shields.io/docsrs/wherex)](https://docs.rs/wherex)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[🇮🇩 Bahasa Indonesia](README.id.md) · [Architecture](docs/ARCHITECTURE.md) · [Platforms](docs/PLATFORMS.md) · [Releasing](docs/RELEASING.md)

</div>

---

## ✨ Features

| | Feature | Notes |
|---|---|---|
| 🔎 | **`where` / `which -a` behaviour** | Searches `PATH`, honours `PATHEXT` on Windows (and the current directory first, like native `where`) |
| 📚 | **`whereis` mode** (`-w`) | Binaries **and** man pages **and** sources, like Linux `whereis` (`-b` `-m` `-s` filters) |
| 🎨 | **`bat`-style preview** (`-p`) | Syntax highlighting, line numbers, grid, themes; hex dump for binaries (`--hex`) |
| 🔗 | **Pipe friendly** | Reads names from stdin; plain output when piped; `--json`; `-0` for `xargs -0` |
| 🌈 | **Colors + emoji** | Automatic on terminals, off in pipes; `NO_COLOR`, `--color`, `--no-emoji` respected |
| 🙈 | **Shadow detection** | Shows which match is *active* (✅) and which are *shadowed* (🙈) |
| 🧬 | **File intelligence** (`-l`) | ELF / PE / Mach-O / script (shebang) / text detection, size, permissions, mtime, symlink target |
| 🌟 | **Globs** | `wherex 'py*' '*.sh'` |
| 💡 | **Did you mean?** | Typo suggestions: `gti` → `git` |
| 🩺 | **`--doctor`** | Finds duplicate, dead, relative and empty `PATH` entries and lists shadowed commands |
| ⌨️ | **Shell completions** | bash, zsh, fish, elvish, PowerShell |
| 🔗 | **Symlink resolve** (`-L`) | Print the real location |

## 📦 Installation

### From crates.io

```bash
cargo install wherex
```

This installs two binaries: `wherex` and the short alias `wx`.

Build without the syntax highlighter (smaller binary, no `syntect`):

```bash
cargo install wherex --no-default-features
```

### Pre-built binaries

Download the archive for your platform from the
[Releases page](https://github.com/cumulus13/wherex/releases) (Linux gnu/musl, ARM, RISC-V,
Windows, macOS, FreeBSD, Android/Termux), or use the installer:

```bash
curl -fsSL https://raw.githubusercontent.com/cumulus13/wherex/main/install.sh | sh
```

### 📱 Termux (Android)

```bash
# Option 1: pre-built binary (armv7l, aarch64, x86_64, i686 are detected automatically)
curl -fsSL https://raw.githubusercontent.com/cumulus13/wherex/main/install.sh | sh

# Option 2: build from source
pkg install rust
cargo install wherex
```

### Shell completions

```bash
wherex --completions bash       > ~/.local/share/bash-completion/completions/wherex
wherex --completions zsh        > ~/.zfunc/_wherex
wherex --completions fish       > ~/.config/fish/completions/wherex.fish
wherex --completions powershell | Out-String | Invoke-Expression      # PowerShell profile
```

## 🚀 Usage

### Basic lookup (like `where`)

```text
❯ wherex pypistats
  ✅ c:\TOOLS\pyx\pypistats.bat
```

Several names get a header, shadowed duplicates are flagged:

```text
❯ wherex python git
🔎 python (3)
  ✅ /usr/local/bin/python
  🙈 /usr/bin/python (shadowed)
  🙈 /opt/venv/bin/python (shadowed)

🔎 git (1)
  ✅ /usr/bin/git
```

### Details (`-l`)

```text
❯ wherex -l git
  ✅ /usr/bin/git
     🐧 ELF executable  ·  3.9 MB  ·  rwxr-xr-x  ·  2026-10-16 14:11:45 UTC
```

### Preview like `bat` (`-p`)

```text
❯ wherex -p pypistats
  ✅ c:\TOOLS\pyx\pypistats.bat
─────┬──────────────────────────────────────────────
     │ 📄 File: c:\TOOLS\pyx\pypistats.bat
─────┼──────────────────────────────────────────────
   1 │ @echo off
   2 │ python "%~dp0pypistats.py" %*
─────┴──────────────────────────────────────────────
```

Binaries are skipped with a hint; add `--hex` to get a colored hex dump.
Control the output with `-n <lines>` (`0` or `--full` = whole file), `--no-numbers` and `--theme <name>`
(`wherex --list-themes`, default env `WHEREX_THEME`).

### `whereis` mode (`-w`)

```text
❯ wherex -w ls
🔎 ls (2)
  ✅ bin /usr/bin/ls
  📖 man /usr/share/man/man1/ls.1.gz
```

Piped, it prints the classic one-line `whereis` format:

```text
❯ wherex -w ls | cat
ls: /usr/bin/ls /usr/share/man/man1/ls.1.gz
```

Use `-b`, `-m`, `-s` to restrict to binaries, man pages or sources.

### Pipes

```bash
# names from stdin
echo "git cargo rustc" | wherex
cat tools.txt | wherex -

# plain paths in a pipe (no colors/emoji) -> use anywhere
wherex node | xargs ls -l
wherex 'py*' -0 | xargs -0 file

# keep colors through a pager
wherex --color always -lp mytool | less -R

# JSON
wherex --json git | jq -r '.[0].matches[0].path'
```

### Typos and the doctor

```text
❯ wherex gti
  ❌ gti not found in PATH
  💡 did you mean: git?

❯ wherex --doctor
🩺 PATH doctor (17 entries)
  ✅ #1  /root/.cargo/bin  14 executables
  ✅ #2  /usr/local/bin  131 executables
  🔁 #3  /sbin  duplicate of #4
  ❌ #4  /opt/old/bin  does not exist
...
🙈 Shadowed commands (32)
  python → uses /usr/local/bin/python (shadows /usr/bin/python)
🚧 2 issue(s) found in PATH
```

## 🧭 How output modes are chosen

```mermaid
flowchart TD
    A["Start"] --> B{"--json?"}
    B -- yes --> J["JSON array"]
    B -- no --> C{"-0 / --null?"}
    C -- yes --> N["NUL separated paths"]
    C -- no --> D{"--plain?"}
    D -- yes --> P["Plain paths"]
    D -- no --> E{"stdout is a TTY<br/>or --color always?"}
    E -- yes --> F["Pretty: emoji + colors + headers"]
    E -- no --> P
    F --> G{"--no-emoji or<br/>WHEREX_NO_EMOJI?"}
    G -- yes --> F2["Pretty, without emoji"]
    G -- no --> F
```

## 🔬 What happens on a lookup

```mermaid
flowchart LR
    subgraph Input
        ARGS["CLI names / globs"]
        STDIN["stdin (piped or '-')"]
    end
    ARGS --> NAMES["Unique names"]
    STDIN --> NAMES
    NAMES --> MODE{"whereis mode?"}
    MODE -- no --> PATHSEARCH["Search PATH dirs<br/>PATHEXT on Windows"]
    MODE -- yes --> WSEARCH["PATH + std bin dirs<br/>man dirs, src dirs"]
    PATHSEARCH --> HITS["Matches"]
    WSEARCH --> HITS
    HITS --> INFO{"-l / -p / --json?"}
    INFO -- yes --> SNIFF["Inspect: kind, size, perms, mtime"]
    INFO -- no --> OUT
    SNIFF --> OUT["Render"]
    OUT --> PREV{"-p ?"}
    PREV -- yes --> HL["Highlight with syntect<br/>or hex dump"]
    HITS -- none --> SUG["Suggest similar names<br/>exit code 1"]
```

## 🧾 Command line reference

| Flag | Description |
|---|---|
| `NAME...` | Command names or globs. `-` reads names from stdin. Piped stdin with no args works too |
| `-1`, `--first` | Only the first match per name (like `which`) |
| `-l`, `--long` | Type, size, permissions, modification time, symlink target |
| `-L`, `--resolve` | Resolve symlinks and print real paths |
| `-p`, `--preview` | Syntax-highlighted preview of each match |
| `-n`, `--lines <N>` | Preview lines, default `40` (`0` = all) |
| `--full` | Preview whole file |
| `--no-numbers` | Hide preview line numbers |
| `--hex` | Hex dump binaries in preview |
| `--theme <THEME>` | Preview theme (`--list-themes`) |
| `-w`, `--whereis` | whereis mode (binaries + man pages + sources) |
| `-b` / `-m` / `-s` | whereis: binaries / man pages / sources only |
| `--json` | JSON output |
| `-0`, `--null` | NUL-separated output |
| `--plain` | No decorations/emoji (default in pipes) |
| `--color <auto\|always\|never>` | Color control |
| `--no-emoji` | Disable emoji |
| `--no-cwd` | Windows: do not search the current directory first |
| `--path <PATH>` | Search this PATH-style list instead of `$PATH` |
| `--doctor` | Diagnose `PATH` |
| `--no-suggest` | Do not print "did you mean" hints |
| `-q`, `--quiet` | No output, exit code only |
| `--completions <SHELL>` | Print shell completions |
| `-h`, `-V` | Help, version |

### Environment

| Variable | Effect |
|---|---|
| `WHEREX_THEME` | Default preview theme |
| `WHEREX_NO_EMOJI` | Disable emoji |
| `NO_COLOR` | Disable colors ([no-color.org](https://no-color.org)) |
| `PATH`, `PATHEXT` | Search directories / Windows executable extensions |
| `MANPATH`, `PREFIX` | whereis mode: man page dirs / Termux prefix |

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Everything was found (`--doctor`: no issues) |
| `1` | At least one name was not found (`--doctor`: issues found) |
| `2` | Usage or I/O error |

## 🌍 Platform support

| Platform | Targets |
|---|---|
| 🪟 Windows | `x86_64`, `i686`, `aarch64` (MSVC) |
| 🐧 Linux (glibc) | `x86_64`, `aarch64`, `armv7` (hf), `arm` (armv6), `i686`, `riscv64gc`, `ppc64le`, `s390x` |
| 🐧 Linux (musl, static) | `x86_64`, `aarch64`, `armv7` (hf) |
| 🍎 macOS | `x86_64`, `aarch64` (Apple Silicon) |
| 😈 FreeBSD | `x86_64` |
| 📱 Android / **Termux** | `armv7-linux-androideabi` (**armv7l**), `aarch64-linux-android`, `x86_64-linux-android`, `i686-linux-android` |

Details, including terminal requirements (24-bit color for highlighting), are in [docs/PLATFORMS.md](docs/PLATFORMS.md).

## 🛠️ Building from source

```bash
git clone https://github.com/cumulus13/wherex
cd wherex
cargo build --release      # target/release/wherex and target/release/wx
cargo test
```

The syntax highlighter uses `syntect` with its **pure-Rust** regex engine, so there are no C
dependencies and cross-compilation (musl, Android, ARM) just works.

## 🤝 Contributing

Issues and pull requests are welcome. Please run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` before submitting. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for a tour of the code.

## 📄 License

MIT © 2026 [Hadi Cahyadi](mailto:cumulus13@gmail.com) — see [LICENSE](LICENSE).

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)