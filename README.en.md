# SnipDrop 1.1.0

[Download the standalone Windows x64 EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.1.0/SnipDrop.exe) · [ZIP and checksums](https://github.com/Enoogo/SnipDrop/releases/tag/v1.1.0) · [简体中文](README.md)

Press **Ctrl+Alt+S** to take a screenshot. With Drop enabled, each capture appears as a floating thumbnail. Arrange several shots on your screen, then drag the files to a folder, chat, or upload area.

## Get started

1. Put `SnipDrop.exe` in a writable folder on Windows 10 or 11 x64 and run it. You don't need Rust. This build is unsigned and may prompt for elevation on administrator accounts.
2. Right-click the system tray icon and open **Settings → Save**. SnipDrop creates a `Temp` folder next to the EXE on the first quick save. Click the path to change folders. You can save as PNG, JPEG, or WebP.
3. Under **Settings → Drop**, turn on **Enable Drop**. It's off by default. Turn on **Edit after capture** if you want to add annotations before clicking Save.
4. Press **Ctrl+Alt+S** and drag to select an area or click a detected window. Click an info icon for help.

## Move, drop, and dismiss thumbnails

- **Move a thumbnail** by dragging and releasing right away. The thumbnail you're moving stays on top. Nearby thumbnails move out of the way by default. Press Esc to cancel.
- **Drop a file** by holding the pointer within a **12-pixel radius** for more than **500 ms** before you release the mouse button. Reaching the edge of the circle restarts the timer. You can change both values in Drop settings. The same rule applies to the desktop, so pausing there can move the file to your desktop.
- File Explorer normally moves the original. Apps that only accept copies leave the original in place. If the target rejects the file, the thumbnail stays where you released it.
- Right-click to dismiss one thumbnail. To dismiss them all, assign **Clear all thumbnails** under **Settings → Shortcuts → Drop**. **Both actions delete the associated files by default.** To keep them, turn on **Keep files when dismissing thumbnails**. Turning Drop off or exiting SnipDrop leaves files in place.

## Appearance and layout

New thumbnails start at 30% of the original size. Enter a percentage greater than zero and up to 100, then press Enter. Shadows and rounded corners are on by default. The initial corner radius is 8 pixels. These options only affect the previews. Drop adds a number to duplicate filenames.

**Allow thumbnails to overlap** is off by default. **Minimum spacing** sets the distance between thumbnail edges. It starts at 8 pixels. Set it to 0 to let the edges touch, or turn on overlap to stack thumbnails freely.

Thumbnails start in the upper-left corner of your primary screen and fill rows first. Pick any corner and choose whether to fill rows or columns first. SnipDrop gives priority to thumbnails you position by hand. When space runs out, it reduces the gaps first, then rearranges and shrinks thumbnails as needed.

## Upgrading from 1.0.0

SnipDrop keeps your saved preferences in `%APPDATA%\snipdrop\config.toml`. To apply the new shortcuts, choose **Reset all** under **Shortcuts**. This replaces custom bindings. New installations use Ctrl+Alt+S for screenshots and leave the remaining capture and output shortcuts and Clear all thumbnails unassigned. Tool shortcuts are unchanged.

SnipDrop supports English and Simplified Chinese. The default setting follows Windows, using Simplified Chinese on Chinese systems and English elsewhere. If you used a language that's no longer available, SnipDrop switches to the system default. Get updates from [GitHub Releases](https://github.com/Enoogo/SnipDrop/releases).

## Building and license

Run `cargo build --locked --release` on Windows x64 with stable Rust and the MSVC build tools or the GNU toolchain with LLVM-MinGW windres on PATH. Run `pwsh -File scripts/package.ps1 -SkipBuild` to create the portable package in `dist`.

This independent fork of [AirSnip 1.2.1](https://github.com/bd-dxg/airsnip) retains its icon and [GPL-3.0-only license](LICENSE). Changes on 2026-12-19 add the Drop workflow, replace About, isolate app settings and startup tasks, and remove the upstream update channel. See [third-party notices](THIRD-PARTY.md) and the [corresponding source](https://github.com/Enoogo/SnipDrop/tree/v1.1.0).
