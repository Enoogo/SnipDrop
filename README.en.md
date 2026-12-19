# SnipDrop 1.2.0

A single-file screenshot and annotation tool for Windows 10 and 11 x64. Press **Ctrl+Alt+S** to capture a region. Copy it, pin it for reference or drag the saved image into another app.

[Download the EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.2.0/SnipDrop.exe) · [ZIP with both manuals](https://github.com/Enoogo/SnipDrop/releases/download/v1.2.0/SnipDrop-v1.2.0-win-x64.zip) · [Release notes and checksums](https://github.com/Enoogo/SnipDrop/releases/tag/v1.2.0) · [简体中文](README.md)

## First capture

1. Put `SnipDrop.exe` in a writable folder and run it. No Rust installation is needed. The app is unsigned. Windows may show a UAC prompt. Left-click the tray icon for settings or right-click for the menu.
2. Press **Ctrl+Alt+S**. Drag to select a region or click a detected window or control. Scroll to switch between candidates. Drag the handles to adjust the selection.
3. Press **Enter** or **Ctrl+C** to copy. Use **Save** to choose a path or **Quick save** to write the file directly. Esc or right-click backs out. With annotations, the default is to ask for a second press before discarding.
4. To drag a saved file from a floating preview, turn on **Settings → Drop → Enable Drop**. Drop starts off. Enable **Edit after capture** to keep the editor available before saving.

> **Upgrading** — Quit the previous instance first. Preferences now live in `%APPDATA%\snipdrop\config-v2.toml`. Your previous configuration is left untouched. Set your preferred shortcuts, save folder and Drop behavior again. The interface supports English and Simplified Chinese and follows the system language by default.

## Drop

![Drop settings with sample enlargement enabled](Pictures/drop-en.png)

With Drop enabled, releasing a selection saves the full-size image and opens a thumbnail. In editing mode, use **Save** or **Quick save** when finished to create the thumbnail. Enter copies the selection instead.

- **Move** a preview by dragging and releasing promptly. Press Esc to cancel.
- **Drop** a file into Explorer, a chat or an upload area by holding the pointer less than **3 px** from its resting point for more than **300 ms** before releasing. Reaching that radius restarts the timer. Both values are adjustable. The desktop also accepts drops.
- **Check the target.** Explorer normally moves files. Copy-only targets keep the original. If the target refuses the file, the thumbnail remains where you released it.
- **Dismiss** one thumbnail by right-clicking or hovering and clicking the translucent **×** at its top left. The shrink animation is on by default. Disable **Animate dismissal** for instant closing. Assign a shortcut under **Shortcuts → Drop** to clear all thumbnails.

> **Dismissing or clearing thumbnails deletes their linked quick-save files by default.** Turn on **Keep files on dismissal** to keep them. Disabling Drop or quitting preserves files. Clearing previews does not empty the folder.

### Thumbnail sizes

Type a value and press Enter or click outside the field. Size changes affect new previews. The long edge is the larger of width and height. The file keeps its original resolution.

| Option | Default | Effect |
| --- | --- | --- |
| Thumbnail size | 30% | Scale proportionally. Values above 0 and up to 100 are allowed. |
| Minimum long edge | 120 px | Prevent shrinking below this size. Smaller originals stay at their native size. Set 0 to disable. |
| Enlarge small captures | Off | When enabled, enlarge originals below the chosen target to that long edge. This takes priority over the percentage and minimum. |
| Enlarge long edge to | 160 px | An 80 × 40 capture becomes a 160 × 80 preview when enlargement is on. |
| Shadows and rounded corners | On | Corner radius starts at 8 px. |
| Allow thumbnails to overlap | Off | Neighboring images move aside. Default spacing is 8 px. Set 0 for touching edges. |

Choose the starting corner and whether to fill rows or columns first. New thumbnails start on the primary work area. Manually placed thumbnails keep their positions where possible. When space runs out the app reduces spacing and may shrink previews to fit.

## Tools and shortcuts

![The Tools tab lists the default annotation keys](Pictures/shortcuts-en.png)

Hover over a toolbar button for a hint. Choose a tool and drag inside the selection. Use **V** to select and move objects. Arrow keys move by 1 px, or 5 px with Shift. Delete or Backspace removes the selected annotation. Ctrl+Z undoes and Ctrl+Shift+Z redoes. Configure the visible tools under **Toolbar**. Hidden tools still work via shortcuts.

For a screen color, start capturing and leave the region unselected. Move the pointer or use arrow keys to fine-tune the sample. Tap Shift to cycle through HEX, RGB and HSL. Press C to copy and exit.

Under **Shortcuts**, click a key field and press the desired key combination. Hover over a row to reveal its clear button. Reset all replaces custom bindings. Capture uses Ctrl+Alt+S and scroll capture uses **L**. Re-capture, full screen, last area, save, quick save, pin, pin border and clear thumbnails start unassigned.

## Scroll capture

Select a scrolling area and press **L** while the editor is open. If Drop is on, enable editing first. Scroll down manually with some overlap between views. Ctrl+Z removes the last segment. If stitching fails, scroll back a little and try smaller steps.

Press **Enter** to copy and save a PNG in `%USERPROFILE%\Pictures\snipdrop`, **Ctrl+S** to save as, or **Esc** to cancel. The default height limit is 30,000 px. Logs are available under General.

## Saving

![Save location, file naming template and format](Pictures/save-en.png)

Quick saves go to `Temp` beside the EXE by default. Click the path to change it. PNG, JPEG and lossless WebP are supported. Enable clipboard copying if needed. A template such as `shot_$yyyy$-$MM$-$dd$_$HH$-$mm$-$ss$` uses local time. Use `$ts$` for Unix milliseconds. Check the preview before saving. Duplicate names get a suffix unless overwrite is selected. Drop always uses unique names.

## Pinning and appearance

Use the pin button or the tray command to pin a clipboard image. Drag to reposition, scroll to zoom, and hold Ctrl while scrolling to adjust opacity. Press Space to annotate, then Space or Enter to apply. Right-click for edit, copy, save and close options. Double-click or press Esc to close.

Choose system, light or dark appearance. Automatic or fixed scaling from 100% to 200% affects controls only. For manual updates, visit [Releases](https://github.com/Enoogo/SnipDrop/releases).

## Source and license

Build on Windows with Rust stable using `cargo build --locked --release`. The GNU target uses the bundled linker and requires LLVM-MinGW windres on PATH. MSVC requires C++ Build Tools and the Windows SDK. Package with `pwsh -NoProfile -File scripts/package.ps1`.

Adapted from [AirSnip 1.2.1](https://github.com/bd-dxg/airsnip) under [GPL-3.0-only](LICENSE). See [third-party notices](THIRD-PARTY.md) and [versioned source](https://github.com/Enoogo/SnipDrop/tree/v1.2.0).
