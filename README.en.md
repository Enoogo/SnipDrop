<img src="Pictures/logo.png" width="84" align="right" alt="SnipDrop SD monogram">

# SnipDrop 1.5.2

A single-file screenshot and annotation tool for Windows 10 and 11 x64. Press **Ctrl+Alt+S** to capture a region. Copy it, pin it for reference or drag the saved image into another app.

[Download the EXE](https://github.com/Enoogo/SnipDrop/releases/download/v1.5.2/SnipDrop.exe) · [ZIP with both manuals](https://github.com/Enoogo/SnipDrop/releases/download/v1.5.2/SnipDrop-v1.5.2-win-x64.zip) · [Release notes and checksums](https://github.com/Enoogo/SnipDrop/releases/tag/v1.5.2) · [简体中文](README.md)

## First capture

1. Put `SnipDrop.exe` in a writable folder and run it. No Rust installation is needed. The app is unsigned. Windows may show a UAC prompt. Left-click the tray icon for settings or right-click for the menu.
2. Press **Ctrl+Alt+S**. Drag to select a region or click a detected window or control. Scroll to switch between candidates. **Drop is enabled by default.** Releasing the mouse saves a full-resolution file beside the EXE in the `Temp` folder and displays a thumbnail in the upper left.
3. Drag the thumbnail to a folder or chat, pause for 300 ms and release. To annotate first, enable **Settings → Drop → Edit after capture**. To copy every capture to the clipboard, enable **Also copy to the clipboard** under **Save**.
4. With Drop disabled, the editor opens after selection. Adjust the handles, press **Enter** or **Ctrl+C** to copy, use **Save** to choose a path or **Quick save** to use your template. Press Esc or right-click to back out.

> **Upgrading from 1.4.0** — Quit the previous instance first. Your existing choices in `%APPDATA%\snipdrop\config-v2.toml` carry over, including your theme color and editing preferences. The previous scroll height setting is ignored. Shortcut help starts off for new users. Existing preferences are retained. Check the save folder and Windows startup setting if the EXE has moved.

## Selecting a region

![Capture shortcuts](Pictures/capture-keys-en.png)

Hold **Shift** before dragging for a square. Press it partway through a drag to preserve the current aspect ratio. Releasing it restores free selection. A tap cycles the color format. Under **Shortcuts → Capture** you can remap the square key, format key, copy-color key and exit key. The **i** buttons explain when these bindings apply.

Under **General → Mouse wheel**, pick **Change snap level** or **Adjust pointer speed**. For precision, scroll up to slow the pointer in stages and down to restore the original speed. Speed changes apply only during selection and reset for each capture. Turn on **Show shortcut help** to see an expandable hint in the lower-left corner. **Snap to controls** needs **Snap to windows**.

## Drop

![Drop settings with sample enlargement enabled](Pictures/drop-en.png)

With Drop enabled, releasing a selection saves the full-size image and opens a thumbnail. In editing mode, use **Save** or **Quick save** when finished to create the thumbnail. Enter copies the selection instead.

- **Move** a preview by dragging and releasing promptly. Press Esc to cancel.
- **Drop** a file into Explorer, a chat or an upload area by stopping for **300 ms** before releasing. In **Drop → Placement and drag**, set a speed threshold in pixels per second and a low-speed duration. The default threshold of **0 px/s** requires a stationary pointer. Exceeding the threshold restarts the timer. The desktop also accepts drops.
- **Timeout** starts once the low-speed duration is reached. With the default values, release between 300 ms and 1300 ms after stopping. After timeout, release the mouse and begin a fresh drag. Both the speed and duration conditions must be met again. Set the timeout to 0 to keep the release window open indefinitely.
- **Slide animation** moves the capture into position while resizing it. Rounded corners appear gradually when enabled. Slide and dismissal animations can be switched independently.
- **Capture thumbnails** is off by default. **Capture pins** is on by default. Both switches are under **Drop** and apply to existing windows.
- **Check the target.** Explorer normally moves files. Copy-only targets keep the original. If the target refuses the file, the thumbnail remains where you released it.
- **Dismiss** one thumbnail by choosing **Close** from its right-click menu or hovering and clicking the translucent **×** at its top left. The shrink animation is on by default. Disable **Animate dismissal** for instant closing. Assign a shortcut under **Shortcuts → Drop** to clear all thumbnails.

> **Dismissing or clearing thumbnails deletes their linked quick-save files by default.** Turn on **Keep files on dismissal** to keep them. Disabling Drop or quitting preserves files. Clearing previews does not empty the folder.

### Click, zoom and reuse

Scroll up over a thumbnail to enlarge it or down to shrink it. This affects only that preview. To disable this feature, turn off **Menu → Zoom with the wheel**. Both thumbnails and pins use nearest-neighbor enlargement to keep pixel edges crisp.

Right-click a thumbnail to open its menu. The menu appears beside the image when space allows and minimizes overlap near screen edges. **Arrange thumbnails** puts the remaining thumbnails in capture order, starting at your chosen corner and filling rows or columns with no empty slots. **Edit** loads the saved image. Annotate it, then press **Enter**, **Space** or **Save**. An edited copy with an `-edit` suffix becomes the new drag source. The original stays on disk. Esc cancels. Use **Copy** to copy the image or **Save** to save another copy. **Close all** affects only the current window type.

![Shared menu settings](Pictures/menu-settings-en.png)

Under **Menu**, drag the six dots beside a command to change its order and use the switch to show or hide it. **Reset all pins** restores the initial position and dimensions of every pin while retaining edits. It appears only on pins. **Arrange thumbnails** is specific to Drop.

**Toggle Drop** under **Shortcuts → Drop** switches the feature on or off. Disabling it dismisses current thumbnails and leaves files in place.

![All three Drop shortcuts start unassigned](Pictures/drop-keys-en.png)

**Reuse a capture.** Go to **Shortcuts → Drop → Hold to copy and keep**, click the key field and press and release Ctrl, or record a key combination. Hold the binding from the start of the drag until after releasing the mouse. SnipDrop requests a file copy and keeps the thumbnail for your next drop. A move-only target may reject the copy. All three Drop shortcuts start unassigned. Clearing all thumbnails honors the animation and file retention switches.

### Thumbnail sizes

Type a value and press Enter or click outside the field. Size changes affect new previews. The long edge is the larger of width and height. The file keeps its original resolution.

| Option | Default | Effect |
| --- | --- | --- |
| Thumbnail size | 30% | Scale proportionally. Values above 0 and up to 100 are allowed. |
| Minimum long edge | 120 px | Prevent shrinking below this size. Smaller originals stay at their native size. Set 0 to disable. |
| Enlarge small captures | On | When enabled, enlarge originals below the chosen target to that long edge. This takes priority over the percentage and minimum. |
| Enlarge long edge to | 160 px | An 80 × 40 capture becomes a 160 × 80 preview when enlargement is on. |
| Shadows and rounded corners | On | Corner radius starts at 8 px. |
| Allow thumbnails to overlap | Off | Neighboring images move aside. Default spacing is 8 px. Set 0 for touching edges. |

Choose the starting corner and whether to fill rows or columns first. New thumbnails start on the primary work area. Manually placed thumbnails keep their positions where possible. When space runs out the app reduces spacing and may shrink previews to fit.

## Tools and shortcuts

![Toolbar settings show the same symbols and color chips as the editor](Pictures/toolbar-en.png)

| Shortcut | Tool | Shortcut | Tool |
| --- | --- | --- | --- |
| V | Move | 1 | Rectangle |
| 2 | Arrow | 3 | Text |
| 4 | Blur | 5 | Highlighter |
| 6 | Spotlight | 7 | Number, check or cross |
| 8 | Line | 9 | Ellipse |
| 0 | Freehand | W | Watermark |

Select one of the two solid colors or the gradient. Double-click a solid color to change its hue, saturation and brightness or choose a preset. Double-click the gradient to cycle palettes. The check mark shows your selection.

![Color picker with hue strip, brightness field and presets](Pictures/colors.png)

Hover over a toolbar button for a hint. Choose a tool and drag inside the selection. Use **V** to select and move objects. Arrow keys move by 1 px, or 5 px with Shift. Delete or Backspace removes the selected annotation. Ctrl+Z undoes and Ctrl+Shift+Z redoes. Under **Toolbar**, drag the six-dot handle to move a tool within its group or reorder a whole group. Drag to the edge to scroll, or press Esc to cancel. Use the switches to show or hide tools. Hidden tools still work via shortcuts.

For a screen color, start capturing and leave the region unselected. Move the pointer or use arrow keys to fine-tune the sample. Tap Shift to cycle through HEX, RGB and HSL. Press C to copy and exit.

![Output shortcuts](Pictures/shortcuts-en.png)

Under **Shortcuts**, click a key field and press the desired key combination. Hover over a row to reveal its clear button. Reset all replaces custom bindings. Capture uses Ctrl+Alt+S and scroll capture uses **L**. Re-capture, full screen, last area, save, quick save, pin, pin border and clear thumbnails start unassigned.

## Scroll capture

Select a scrolling area and press **L** while the editor is open. If Drop is on, enable editing first. Scroll down manually with some overlap between views. Ctrl+Z removes the last segment. If stitching fails, scroll back a little and try smaller steps.

Press **Enter** to copy and save a PNG in `%USERPROFILE%\Pictures\snipdrop`, **Ctrl+S** to save as, or **Esc** to cancel. PNG export supports up to 2,147,483,647 pixels on a side, subject to available storage and system resources. Version 1.5.1 also de-duplicates content when scrolling upward or revisiting an already captured region. Version 1.5.2 adds F7 auto-scroll up and F8 auto-scroll down. Click the same direction again to pause. Image segments beyond the 64 MiB memory budget use a temporary file. The PNG is streamed to disk. If the image is too large for the clipboard, use the saved file. Choose PNG for images that exceed JPEG or WebP dimensions. Logs are available under General.

## Saving

![Save location, file naming template and format](Pictures/save-en.png)

Quick saves go to `Temp` beside the EXE by default. Click the path to change it. PNG, JPEG and lossless WebP are supported. Enable clipboard copying if needed. A template such as `shot_$yyyy$-$MM$-$dd$_$HH$-$mm$-$ss$` uses local time. Use `$ts$` for Unix milliseconds. Check the preview before saving. Duplicate names get a suffix unless overwrite is selected. Drop always uses unique names.

## Pinning and appearance

![Capture wheel modes in General](Pictures/general-en.png)

In **General**, choose whether to **copy** (default) or **pin** the selection when you double-click an empty part of it.

Set **General → Pinned image position** to **Original capture position** or **Center of screen**. Clipboard images open on the display under the pointer.

Use the pin button or the tray command to pin a clipboard image. Drag to reposition, scroll to zoom, and hold Ctrl while scrolling to adjust opacity. Press Space to annotate, then Space or Enter to apply. Right-click for edit, copy, save and close options. Double-click or press Esc to close.

![Theme and UI scale in dark mode](Pictures/appearance-en.png)

The pin border starts at 1 px in blue (#1E90FF). Click the color swatch or enter a six-digit hex value. Choose a width from 1 to 32 px, or turn **Show pin border** off. The border keeps a fixed width when zooming and is excluded from copied and saved images.

Choose system, light or dark mode from the **Theme** menu. Select one of eight theme colors. Blue is the default. The **UI scale** menu offers automatic or fixed scaling from 100% to 200%. Scaling affects controls only. For manual updates, visit [Releases](https://github.com/Enoogo/SnipDrop/releases).

## Source and license

Build on Windows with Rust stable using `cargo build --locked --release`. The GNU target uses the bundled linker and requires LLVM-MinGW windres on PATH. MSVC requires C++ Build Tools and the Windows SDK. Package with `pwsh -NoProfile -File scripts/package.ps1`.

Open **Settings → About** to see the version, copyright, license and GitHub repository.

![About SnipDrop](Pictures/about-en.png)

Released under [GPL-3.0-only](LICENSE). See [third-party notices](THIRD-PARTY.md) and [versioned source](https://github.com/Enoogo/SnipDrop/tree/v1.5.2).
