// SPDX-License-Identifier: GPL-3.0-only
//! Settings (US English, I18N). Compact labels for the four-column toolbar grid.

use crate::i18n::SettingsKey;

/// 设置面板文案（English）。
pub(in crate::i18n) fn settings(k: SettingsKey) -> &'static str {
    use SettingsKey::*;
    match k {
        NavMenu => "Menu",
        PinReset => "Reset all pins",
        MenuHelp => "Drag the six dots to reorder items. Reset appears only on pins, Arrange only on thumbnails.",
        PinCapture => "Capture pins",
        DropCapture => "Capture thumbnails",
        DropSlide => "Slide animation",
        DropTimeout => "Timeout",
        DropTimeoutHelp => {
            "Timing starts after the slow hold. After timeout release, drag again and meet both conditions. Use 0 for no timeout."
        }
        PinFrame => "Show pin border",
        PinWidth => "Border width",
        PinColor => "Border color",
        PinStyleHelp => {
            "Click the swatch or enter a six-digit hex color such as #1E90FF. Width is 1 to 32 px and stays fixed when zooming. The border is excluded from exports."
        }
        WheelMode => "Mouse wheel",
        WheelLevel => "Change snap level",
        WheelSpeed => "Adjust pointer speed",
        WheelHelp => "During capture only. Scroll up to slow the pointer, down to restore it up to the original speed.",
        KeyDropToggle => "Toggle Drop",
        KeyRatio => "Square selection",
        KeyRatioHelp => {
            "Hold before dragging for a square. Hold mid-drag to lock the current aspect ratio. Release to unlock."
        }
        KeyColorFormat => "Color format",
        KeyColorCopy => "Copy color",
        KeyExit => "Exit capture",
        KeyFormatHelp => {
            "Tap before selecting during capture to cycle formats. Holding the square key to drag does not switch formats."
        }
        KeyCopyHelp => "During capture, copy the color under the pointer before selecting.",
        KeyExitHelp => "During capture, cancel the current action or exit.",
        NavGeneral => "General",
        NavToolbar => "Toolbar",
        NavHotkeys => "Shortcuts",
        NavSave => "Save",
        NavAppearance => "Appearance",
        NavDrop => "Drop",
        DropWheel => "Zoom with the wheel",
        DropArrange => "Arrange thumbnails",
        KeyCopyDrop => "Hold to copy and keep",
        PinLocation => "Pinned image position",
        ScaleLabel => "UI scale",
        AccentLabel => "Theme color",
        NavAbout => "About",
        ThemeLabel => "Theme",
        DoublePrefix => "Double-click to",
        DoubleSuffix => "the selection",
        DropCaptureTitle => "Capture and size",
        DropLookTitle => "Appearance",
        DropPlaceTitle => "Placement and drag",
        DropActionTitle => "Files and capture",
        AboutCopyright => "Copyright © 2026 Enoogo",
        DropEnabled => "Enable Drop",
        DropEdit => "Edit after capture",
        DropMinEdge => "Minimum long edge",
        DropEnlarge => "Enlarge small captures",
        DropEnlargeEdge => "Enlarge long edge to",
        DropAnimate => "Animate dismissal",
        DropSizeHint => {
            "The minimum applies after scaling. Smaller originals stay at their native size. Enter 0 for no minimum."
        }
        DropEnlargeHint => "Only originals below the target are enlarged. Size settings apply to new thumbnails.",
        DropScale => "Thumbnail size",
        DropKeep => "Keep files on dismissal",
        DropShadow => "Show shadows",
        DropRounded => "Round thumbnail corners",
        DropRadius => "Corner radius",
        DropOverlap => "Allow thumbnails to overlap",
        DropRepulsion => "Minimum spacing",
        DropRepulsionHelp => {
            "Nearby thumbnails move aside to keep this much space between their edges. Set it to 0 to let the edges touch."
        }
        DropCorner => "Starting corner",
        DropOrder => "Fill order",
        TopLeft => "Top left",
        TopRight => "Top right",
        BottomLeft => "Bottom left",
        BottomRight => "Bottom right",
        RowsFirst => "Fill rows first",
        ColumnsFirst => "Fill columns first",
        DropSpeed => "Speed threshold",
        DropSlowTime => "Low-speed duration",
        KeyClearDrop => "Clear all thumbnails",
        DropDeleteFailed => "These files may have changed or may be in use. SnipDrop left them in place.",
        LogHelp => "You can delete these logs at any time. They don’t contain passwords.",
        DirHelp => "Click the path to choose a different folder.",
        DropSpeedHelp => {
            "Keep the pointer at or below this speed for the set time before releasing to drop a file. At 0 px/s, stop moving. Faster movement restarts the timer."
        }
        DropSaveHint => "Drop uses your Save settings and keeps the image at its original size.",
        DropMoveHint => "Drag to reposition a thumbnail. Press Esc to cancel.",
        DropDismissHint => "When off, closing or clearing thumbnails also deletes the linked files.",
        DropFailed => "Couldn’t display or drag the thumbnail. Check the saved file and try again.",

        GeneralAutostart => "Start with Windows",
        GeneralConfirmCancel => "Press Esc or right-click twice to discard edits and exit",
        GeneralLanguage => "Language",
        GeneralPinOriginal => "Original capture position",
        GeneralPinCenter => "Center of screen",
        GeneralDoubleClickCopy => "copy",
        GeneralDoubleClickPin => "pin",
        GeneralWindowSnap => "Snap to windows",
        GeneralControlSnap => "Snap to controls",
        GeneralKeyHints => "Show shortcut help",
        GeneralColorPicker => "Color picker and magnifier",
        GeneralOpenLogFolder => "Scrolling capture logs",
        GeneralOpenLogFolderBtn => "Open log folder",
        LanguageFollowSystem => "Use system language",

        GroupTools => "Tools",
        GroupColors => "Colors",
        GroupEdit => "Edit",
        GroupOutput => "Output",
        GroupFile => "Files",

        ToolMove => "Move",
        ToolRect => "Rectangle",
        ToolArrow => "Arrow",
        ToolText => "Text",
        ToolHighlight => "Highlighter",
        ToolBlur => "Blur",
        ToolGlow => "Spotlight",
        ToolNumber => "Number",
        ToolLine => "Line",
        ToolEllipse => "Ellipse",
        ToolFreehand => "Freehand",
        ToolWatermark => "Watermark",

        SlotColor1 => "Color 1",
        SlotColor2 => "Color 2",
        SlotGradient => "Gradient",
        SlotColorFallback => "Color",
        SlotFill => "Fill",
        SlotLine => "Stroke",
        SlotUndo => "Undo",
        SlotRedo => "Redo",
        SlotTextRow => "Text tools",
        SlotPin => "Pin",
        SlotLongshot => "Scroll",
        SlotCopy => "Copy",
        SlotSave => "Save",
        SlotQuickSave => "Quick save",
        ToolbarFooterHint => {
            "Drag the six dots to reorder a group or move a tool within its group. Use the switches to show or hide tools. Shortcuts still work when hidden."
        }

        KeyTabCapture => "Capture",
        KeyTabOutput => "Output",
        KeyTabTools => "Tools",
        KeyShot => "Screenshot",
        KeyRecapture => "Recapture",
        KeyFullscreen => "Full screen",
        KeyLastArea => "Last region",
        KeySave => "Save",
        KeyQuickSave => "Quick save",
        KeyPinBorder => "Toggle border",
        KeyLongshot => "Scroll capture",
        KeyResetAll => "Reset all",
        KeyCapturing => "Press a key…",
        KeyUnbound => "Not set",
        KeyMouseMiddle => "Middle button",
        KeyMouseSide1 => "Mouse side 1",
        KeyMouseSide2 => "Mouse side 2",
        KeyUnknown => "Key {vk}",
        KeyConflict => "This shortcut is already assigned to {name}.",
        KeyClearConfirm => "Clear the shortcut for “{name}”? You can still use the tray menu.",
        KeyResetConfirm => "Reset all {count} shortcuts to their defaults? This will replace your custom shortcuts.",
        KeyModifierNote => "Shortcuts without modifiers can override keys in other apps. Try adding Ctrl or Alt.",

        SaveNotify => "Show a notification after a quick save",
        SaveAlsoCopy => "Also copy to the clipboard",
        SaveDir => "Save location",
        SaveName => "File name",
        SaveFormat => "Format",
        SaveOnExist => "If the file exists",
        SavePreview => "Preview",
        SaveOpenFolder => "Open folder",
        SaveVarHelp => "Variables",
        SaveDirMissing => {
            "Folder does not exist yet: {dir}\nSave an image first, or click \u{201c}Save location\u{201d} to pick an existing folder."
        }
        SaveTemplateEmpty => "Save path template is empty: fill it in on the Save page.",
        SaveTemplateNoName => "Save path template has no file name: add one (variables allowed).",
        SaveNameInvalidChars => {
            "File name \u{201c}{name}\u{201d} contains characters Windows does not allow (< > : \" | ? *)."
        }
        SaveNameControlChars => "File name contains control characters.",
        SaveNameAllTaken => {
            "Too many files with the same name: \u{201c}{stem}-1\u{201d} to \u{201c}{stem}-9999\u{201d} are all taken. Clean up the folder or set \u{201c}If the file exists\u{201d} to \u{201c}Overwrite\u{201d}."
        }
        SaveDirCreateFailed => "Could not create folder {dir}: {e}",
        ExistingRename => "Add a number",
        ExistingOverwrite => "Overwrite",

        VarYear => "Four-digit year, e.g. 2026",
        VarYearShort => "Two-digit year, e.g. 26",
        VarMonth => "Two-digit month 01\u{2013}12",
        VarDay => "Two-digit day 01\u{2013}31",
        VarHour => "Two-digit hour (24h) 00\u{2013}23",
        VarMinute => "Two-digit minute 00\u{2013}59",
        VarSecond => "Two-digit second 00\u{2013}59",
        VarTimestamp => "Unix time in milliseconds",
        VarEnv => "Environment variable, e.g. %USERPROFILE%, %TEMP%",

        ThemeFollowSystem => "Use system theme",
        ThemeLight => "Light",
        ThemeDark => "Dark",
        ScaleAuto => "Auto",
        Scale100 => "100%",
        Scale125 => "125%",
        Scale150 => "150%",
        Scale175 => "175%",
        Scale200 => "200%",
        ScaleAutoValue => "Auto",

        AboutAppName => "SnipDrop",
        AboutHomepage => "Site: always free",
        AboutRepo => "Project page",
        AboutLicenses => "Licenses",
        AboutCheckUpdate => "Version",
        AboutAutoCheck => "Check on startup",
        UpdateModeOff => "Off",
        UpdateModeNotify => "Check and notify",
        UpdateModeSilent => "Silent background update",
        AboutReward => "Support this project",
        AboutRewardLine1 => "Built and maintained in spare time:",
        AboutRewardLine2 => "chasing OS changes, fixing bugs, adding features.",
        AboutRewardLine3 => "Scan with WeChat to support it \u{2014}",
        AboutRewardLine4 => "every bit keeps it going.",
        AboutFeedback => "Feedback",
        AboutRefundNote => "Free of charge · Bought from a third party? Ask them for a refund",
        AboutLicensesLink => "View list \u{203a}",
        AboutToastCopied => "System info copied",
        AboutToastFailed => "Could not copy system info",
        AboutToastOpen => "Open feedback page",

        UpdateCheck => "Check for updates",
        UpdateChecking => "Checking\u{2026}",
        UpdateUpToDate => "Up to date",
        UpdateToVersion => "Update to v{version}",
        UpdateDownloading => "Downloading {percent}%",
        UpdateInstalling => "Installing\u{2026}",
        UpdateRetry => "Retry",

        WindowTitle => "Settings",
        WindowClassFailed => "Failed to register the settings window class",
        WindowCreateFailed => "Failed to create the settings window: {e}",
        AutostartFailed => {
            "Could not set up auto-start: the scheduled task could not be created or removed.\nCheck whether scheduled tasks are blocked by policy, or whether this account can manage them."
        }
        AutostartNotApplied => {
            "Auto-start could not be enabled:\n{reason}\n\nCommon causes: security software disabled the startup entry, or the program moved. Toggle it off and on again to rebuild it with the current path."
        }
        AutostartStillEnabled => {
            "Auto-start could not be disabled and is still on:\n{reason}\n\nTo disable it completely, delete the task named snipdrop in Task Scheduler."
        }
        AutostartStateNotSet => "Off (no scheduled task)",
        AutostartStateOk => "On (task ready, path matches)",
        AutostartStateDisabled => "Task is disabled (possibly blocked by security software)",
        AutostartStatePathMismatch => "Task path is stale (task runs {actual}, current is {expected})",
        AutostartStateNoLogonTrigger => "Task is missing the at-logon trigger",
        AutostartStateNoCommand => "Task has no usable launch command",
        AutostartStateQueryFailed => {
            "Could not read the task's real state (blocked by policy, or this account cannot query tasks)"
        }
        AutostartStateNoExePath => "Could not determine the current program path, so no auto-start task was written",
        AutostartStateCommandFailed => {
            "Could not create or remove the scheduled task (blocked by policy, or this account cannot manage tasks)"
        }
    }
}
