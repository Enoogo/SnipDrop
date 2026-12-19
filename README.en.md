# SnipDrop 1.0.0

[Download the standalone Windows x64 EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.0.0/SnipDrop.exe) · [ZIP and checksums](https://github.com/Enoogo/SnipDrop/releases/tag/v1.0.0) · [简体中文](README.md)

Run `SnipDrop.exe` on Windows 10 or 11 x64. No Rust installation is required. This build is unsigned and may prompt for elevation on administrator accounts.

1. Right-click the tray icon and open **Settings → Save**. The default quick-save folder is `%USERPROFILE%\Pictures\snipdrop`.
2. In **Settings → Drop**, turn on **Enable Drop**. It starts off. Enabling **Show editor after capture** lets you annotate before clicking Save or pressing Ctrl+S.
3. Press **F1** and drag a selection, click a detected window, or press **F** for the current monitor or **R** for the previous region.
4. Drag a thumbnail to a folder to request a move, or to a file-aware app. Copy-only targets leave the saved file in place. Cancelled and rejected drops keep the thumbnail. Right-click a thumbnail to dismiss it without deleting the file.

Thumbnails start at 20%. Enter a percentage above zero and up to 100, then press Enter. The setting applies to future previews. Files retain the captured resolution. Previews wrap across the primary work area, shrink to fit if needed and reflow after removal. Duplicate filenames get a number in Drop mode. Turning Drop off dismisses the previews and preserves the files.

Configuration lives in `%APPDATA%\snipdrop\config.toml`. Get updates manually from [Releases](https://github.com/Enoogo/SnipDrop/releases).

## Building and license

Run `cargo build --locked --release` on Windows x64 with stable Rust and the MSVC build tools or the GNU toolchain with LLVM-MinGW windres on PATH. Run `pwsh -File scripts/package.ps1 -SkipBuild` to create the portable package in `dist`.

This independent fork of [AirSnip 1.2.1](https://github.com/bd-dxg/airsnip) retains its icon and [GPL-3.0-only license](LICENSE). Changes on 2026-12-19 add the Drop workflow, replace About, isolate app settings and startup tasks, and remove the upstream update channel. See [third-party notices](THIRD-PARTY.md) and the [corresponding source](https://github.com/Enoogo/SnipDrop/tree/v1.0.0).
