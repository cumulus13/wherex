# Platforms

## Release matrix

| Target triple | OS / device | Built with | Archive |
|---|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux PC/server (glibc) | cargo | `.tar.gz` |
| `x86_64-unknown-linux-musl` | Any Linux, static | cross | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | ARM64 Linux, Raspberry Pi 4/5 | cross | `.tar.gz` |
| `aarch64-unknown-linux-musl` | ARM64 Linux, static | cross | `.tar.gz` |
| `armv7-unknown-linux-gnueabihf` | 32-bit ARM (armv7l) Linux | cross | `.tar.gz` |
| `armv7-unknown-linux-musleabihf` | 32-bit ARM (armv7l), static | cross | `.tar.gz` |
| `arm-unknown-linux-gnueabihf` | ARMv6 (Raspberry Pi Zero / 1) | cross | `.tar.gz` |
| `i686-unknown-linux-gnu` | 32-bit x86 Linux | cross | `.tar.gz` |
| `riscv64gc-unknown-linux-gnu` | RISC-V 64 | cross | `.tar.gz` |
| `powerpc64le-unknown-linux-gnu` | POWER (ppc64le) | cross | `.tar.gz` |
| `s390x-unknown-linux-gnu` | IBM Z | cross | `.tar.gz` |
| `armv7-linux-androideabi` | **Termux on 32-bit ARM (armv7l / armv8l userland)** | cross | `.tar.gz` |
| `aarch64-linux-android` | **Termux on ARM64** | cross | `.tar.gz` |
| `x86_64-linux-android` | Termux on x86_64 (emulators, Chromebooks) | cross | `.tar.gz` |
| `i686-linux-android` | Termux on x86 | cross | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows 10/11 | cargo | `.zip` |
| `i686-pc-windows-msvc` | Windows 32-bit | cargo | `.zip` |
| `aarch64-pc-windows-msvc` | Windows on ARM | cargo | `.zip` |
| `x86_64-apple-darwin` | macOS Intel | cargo | `.tar.gz` |
| `aarch64-apple-darwin` | macOS Apple Silicon | cargo | `.tar.gz` |
| `x86_64-unknown-freebsd` | FreeBSD | cross | `.tar.gz` |

Archives are named `wherex-<tag>-<target>.<ext>` and have a `.sha256` file next to them.
Each archive contains `wherex`, the alias `wx`, `README.md`, `LICENSE` and `CHANGELOG.md`.

## Behaviour differences

| Topic | Windows | Unix (Linux, macOS, BSD, Termux) |
|---|---|---|
| Executable test | File exists with an extension from `PATHEXT` (or the exact name you typed, if it has a dot) | File has an execute bit |
| Search order | Current directory first, then `PATH` (`--no-cwd` to skip) | `PATH` only |
| Case sensitivity | Insensitive (names and globs) | Sensitive |
| Permissions in `-l` | `read-only` / `read-write` | `rwxr-xr-x` |
| `whereis` mode | `PATH` binaries; man/src dirs usually do not exist | Binaries, man pages, sources |

## Terminal requirements

* **Colors**: ANSI escape sequences. On Windows, `wherex` enables virtual terminal processing
  itself (Windows 10+). Windows Terminal, VS Code, and modern consoles work; very old `conhost`
  may not render 24-bit colors.
* **Highlighting** uses 24-bit ("true color") sequences. If your terminal does not support them,
  use `--color never` (plain preview) or another terminal.
* **Emoji**: needs a font with emoji. Use `--no-emoji` or `WHEREX_NO_EMOJI=1` otherwise.

## Termux notes

* `uname -m` reports `armv7l` or `armv8l` on 32-bit userlands → use `armv7-linux-androideabi`.
  The installer (`install.sh`) detects this automatically.
* In Termux `PREFIX` is `/data/data/com.termux/files/usr`. `whereis` mode includes
  `$PREFIX/bin` and `$PREFIX/share/man`.
* Building from source: `pkg install rust` then `cargo install wherex`.
  No C libraries are required.

## Verifying a download

```bash
sha256sum -c wherex-v0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
```

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)