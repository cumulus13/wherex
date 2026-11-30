# Architecture

`wherex` is a library crate (`src/lib.rs`) plus two thin binaries (`wherex` and the alias `wx`)
that both call `wherex::run()`.

## Module map

```mermaid
flowchart TD
    MAIN["main.rs / bin/wx.rs<br/>process::exit(run())"] --> APP
    subgraph lib["library: wherex"]
        APP["app.rs<br/>orchestration + rendering"]
        CLI["cli.rs<br/>clap definition"]
        FINDER["finder.rs<br/>PATH / glob / whereis search"]
        INFO["fileinfo.rs<br/>sniff type, size, mode, mtime"]
        PREVIEW["preview.rs<br/>syntect highlight, grid, hex"]
        STYLE["style.rs<br/>colors + emoji"]
        DOCTOR["doctor.rs<br/>PATH diagnostics"]
        SUGGEST["suggest.rs<br/>typo suggestions"]
    end
    APP --> CLI
    APP --> FINDER
    APP --> INFO
    APP --> PREVIEW
    APP --> STYLE
    APP --> DOCTOR
    APP --> SUGGEST
    DOCTOR --> FINDER
    SUGGEST --> FINDER
    PREVIEW --> INFO
    PREVIEW --> STYLE
    STYLE --> INFO
```

| Module | Responsibility |
|---|---|
| `cli` | `Cli` struct (clap derive), `ColorWhen` |
| `finder` | `path_dirs`, `dedup_dirs`, `find_executables`, `whereis`, `list_executables`, `pathext` |
| `fileinfo` | `inspect` → `Info { kind, size, modified, mode, symlink_target }`, helpers (`fmt_utc`, `human_size`, `display_path`) |
| `preview` | `render` (text → highlighted grid, binary → note or hex dump), `list_themes` |
| `style` | `Style { color, emoji }`, path colorizer |
| `doctor` | `--doctor` report |
| `suggest` | Jaro-Winkler / Damerau-Levenshtein / prefix based "did you mean" |
| `app` | `run()`: parse args, decide output mode, search, render, exit code |

## Run sequence

```mermaid
sequenceDiagram
    actor U as User / pipe
    participant A as app::run
    participant F as finder
    participant I as fileinfo
    participant P as preview
    participant S as suggest

    U->>A: wherex -lp git (+ optional stdin)
    A->>A: parse Cli, pick output mode (TTY? color? emoji?)
    A->>A: collect names (args + stdin)
    loop each name
        A->>F: find_executables / whereis
        F-->>A: paths (ordered by PATH)
        opt -l, -p or --json
            A->>I: inspect(path)
            I-->>A: Info
        end
    end
    A->>U: render (pretty / plain / json / null)
    opt -p
        A->>P: render(path, Info, opts)
        P-->>U: highlighted grid or hex dump
    end
    opt nothing found
        A->>S: suggest(name, dirs)
        S-->>U: "did you mean ...?" on stderr
    end
    A-->>U: exit code 0 / 1 / 2
```

## Output mode decision

```mermaid
stateDiagram-v2
    [*] --> Json: --json
    [*] --> Null: -0
    [*] --> Plain: --plain or (not a TTY and color != always)
    [*] --> Pretty: TTY or --color always
    Pretty --> PrettyNoEmoji: --no-emoji / WHEREX_NO_EMOJI
    Json --> [*]
    Null --> [*]
    Plain --> [*]
    Pretty --> [*]
    PrettyNoEmoji --> [*]
```

Colors are decided separately from decorations: `--color auto` colors only on a TTY and honours
`NO_COLOR` and `TERM=dumb`; `--color always` also switches the output to the pretty mode so that
`wherex --color always -p tool | less -R` works.

## Search semantics

```mermaid
flowchart TD
    Q["query"] --> G{"contains * ? [ ?"}
    G -- yes --> GL["list each PATH dir<br/>match file name with globset<br/>keep executables"]
    G -- no --> EX["for each PATH dir<br/>for each candidate name"]
    EX --> CAND{"Windows?"}
    CAND -- yes --> WIN["name + each PATHEXT<br/>(and name itself if it has a dot)"]
    CAND -- no --> UNIX["name as is<br/>must have an exec bit"]
    WIN --> ACC["accept existing files"]
    UNIX --> ACC
    GL --> ACC
    ACC --> DEDUP["de-duplicate paths<br/>(dirs de-duplicated by canonical path)"]
```

* **Directory order is priority.** The first hit is *active* (✅); later hits are *shadowed* (🙈).
* On Windows the current directory is searched first (like `where`); `--no-cwd` disables that.
* Directories that are aliases of each other (`/bin` → `/usr/bin`) are searched once.
* `whereis` mode adds standard binary directories (`/usr/sbin`, `$PREFIX/bin` on Termux,
  `~/.cargo/bin`, `~/.local/bin`, ...), man directories (`MANPATH`, `/usr/share/man`, ...)
  and source directories (`/usr/src`, `/usr/local/src`).

## Preview pipeline

```mermaid
flowchart LR
    F["file"] --> K{"kind"}
    K -- "text / script" --> R["read ≤ 2 MiB"]
    R --> T["split lines, expand tabs"]
    T --> C{"color on?"}
    C -- yes --> H["syntect: syntax by name / extension / shebang<br/>24-bit ANSI"]
    C -- no --> RAW["raw lines"]
    H --> GRID["grid: header, line numbers, footer"]
    RAW --> GRID
    K -- "ELF / PE / Mach-O / data" --> B{"--hex?"}
    B -- yes --> HEX["hex dump"]
    B -- no --> NOTE["one-line note"]
    K -- "archive" --> NOTE
```

With the `preview` cargo feature disabled, `syntect` is not compiled in and previews are plain
(still with the grid).

## Design decisions

* **Pure-Rust regex engine** (`syntect/default-fancy`) → no C toolchain needed for musl, Android
  (Termux) or other cross-compiles.
* **No `unsafe`** (`#![forbid(unsafe_code)]`).
* **stdout is for results, stderr is for diagnostics.** "Not found" and suggestions go to stderr so
  pipelines stay clean; the exit code is the machine-readable signal.
* **Broken pipes are not errors** (`wherex ... | head` exits quietly).
* **Small dependency set**: `clap`, `clap_complete`, `globset`, `serde`/`serde_json`, `strsim`,
  `terminal_size`, `anyhow`, optional `syntect`, and `enable-ansi-support` on Windows.

## Testing

* Unit tests live next to the code (`cargo test --lib`).
* `tests/cli.rs` drives the real binary (exit codes, stdin, JSON, NUL output, globs, shadowing,
  preview, suggestions, doctor) using throw-away directories and the `--path` flag.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)