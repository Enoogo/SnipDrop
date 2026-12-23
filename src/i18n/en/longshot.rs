// SPDX-License-Identifier: GPL-3.0-only
//! 长截图文案：English.

pub(in crate::i18n) fn longshot(k: crate::i18n::LongshotKey) -> &'static str {
    use crate::i18n::LongshotKey::*;
    match k {
        StorageError => "Storage error. Save the captured part.",
        UsePng => "Please save this image as PNG.",
        LargeSaved => "Saved the large image without copying it to the clipboard.\n{path}",
        // 最窄状态条（470px）只有 330px 放文字，这里刻意用短句而不是
        // 「Scroll the page · Press Enter to finish · Ctrl+S to save as…」（ADR 0047）。
        BarIdle => "Scroll or press F7/F8 · Enter to finish · Ctrl+S to save",
        BarTipUndo => "Undo",
        BarTipSaveAs => "Save as",
        BarTipDone => "Done (copy & save)",
        BarTipCancel => "Cancel",
        BarTipAutoUp => "Auto scroll up (click again to pause)",
        BarTipAutoDown => "Auto scroll down (click again to pause)",

        HintCancelled => "Canceled",
        HintFinished => "Finished",
        HintFailed => "Stitching failed: scroll back a little",
        HintTransparent => "No frames captured · set window opacity to 100%",

        ErrorInit => "Failed to start the scrolling capture: {e}",
        ErrorWindow => "Failed to create the scrolling capture window: {e}",
        ErrorViewport => "Invalid viewport size",
    }
}
