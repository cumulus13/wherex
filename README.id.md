<div align="center">

# 🔎 wherex

**`where` / `whereis` / `which` super — ditulis dengan Rust.**

Cari perintah di `PATH` dengan warna, emoji, preview kode berwarna ala `bat`,
dukungan pipe, output JSON, dan `PATH doctor`.
Satu binary kecil untuk **Windows, Linux, macOS, FreeBSD, dan Termux (Android armv7l/aarch64)**.

[English](README.md) · [Arsitektur](docs/ARCHITECTURE.md) · [Platform](docs/PLATFORMS.md)

</div>

---

## ✨ Fitur

- 🔎 **Seperti `where` (Windows) dan `which -a`**: mencari di `PATH`, mendukung `PATHEXT` di Windows
- 📚 **Mode `whereis`** (`-w`): binary, man page, dan source (filter `-b` `-m` `-s`)
- 🎨 **Preview ala `bat`** (`-p`): syntax highlighting, nomor baris, grid, tema; hex dump untuk binary (`--hex`)
- 🔗 **Ramah pipe**: baca nama dari stdin, output polos saat di-pipe, `--json`, `-0` untuk `xargs -0`
- 🌈 **Warna + emoji**: otomatis di terminal, mati di pipe (`NO_COLOR`, `--color`, `--no-emoji`)
- 🙈 **Deteksi bayangan**: ✅ = yang aktif dipakai, 🙈 = tertutup (shadowed) oleh yang lebih awal di `PATH`
- 🧬 **Info file** (`-l`): ELF / PE / Mach-O / script (shebang) / teks, ukuran, permission, waktu ubah, target symlink
- 🌟 **Glob**: `wherex 'py*' '*.sh'`
- 💡 **Saran typo**: `gti` → `git`
- 🩺 **`--doctor`**: cari entri `PATH` yang duplikat, tidak ada, relatif, atau kosong
- ⌨️ **Completion shell**: bash, zsh, fish, elvish, PowerShell

## 📦 Instalasi

```bash
cargo install wherex                       # wherex + alias pendek `wx`
cargo install wherex --no-default-features # tanpa syntax highlighter (lebih kecil)
```

Atau unduh binary dari halaman [Releases](https://github.com/cumulus13/wherex/releases), atau:

```bash
curl -fsSL https://raw.githubusercontent.com/cumulus13/wherex/main/install.sh | sh
```

### 📱 Termux

```bash
# binary siap pakai (armv7l / aarch64 / x86_64 / i686 terdeteksi otomatis)
curl -fsSL https://raw.githubusercontent.com/cumulus13/wherex/main/install.sh | sh

# atau compile sendiri
pkg install rust
cargo install wherex
```

## 🚀 Contoh

```text
❯ wherex pypistats
  ✅ c:\TOOLS\pyx\pypistats.bat

❯ wherex -l git
  ✅ /usr/bin/git
     🐧 ELF executable  ·  3.9 MB  ·  rwxr-xr-x  ·  2026-10-16 14:11:45 UTC

❯ wherex -p pypistats           # preview berwarna ala bat
❯ wherex -w ls                  # mode whereis: bin + man + src
❯ wherex 'py*'                  # glob
❯ echo "git cargo" | wherex     # dari pipe
❯ wherex node | xargs ls -l     # output polos saat di-pipe
❯ wherex --json git | jq .      # JSON
❯ wherex --doctor               # diagnosa PATH
```

Daftar lengkap opsi ada di [README.md](README.md#-command-line-reference) (`wherex --help`).

### Kode keluar

| Kode | Arti |
|---|---|
| `0` | Semua nama ditemukan |
| `1` | Ada nama yang tidak ditemukan (`--doctor`: ada masalah) |
| `2` | Salah penggunaan / error I/O |

## 🛠️ Build dari source

```bash
git clone https://github.com/cumulus13/wherex
cd wherex
cargo build --release
cargo test
```

## 📄 Lisensi

MIT © 2026 [Hadi Cahyadi](mailto:cumulus13@gmail.com)

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)