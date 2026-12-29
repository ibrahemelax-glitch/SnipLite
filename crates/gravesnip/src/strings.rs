//! UI strings (English only) for SnipLite.
//! Based on gravesnip by LoreanXavier (MIT).

macro_rules! strings {
    ($($k:ident => $en:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[allow(dead_code)]
        pub enum S { $($k),* }
        pub fn tr(s: S) -> &'static str {
            match s {
                $(S::$k => $en,)*
            }
        }
    };
}

strings! {
    AppName => "SnipLite";
    On => "On";
    Off => "Off";
    Back => "Back";

    // Toasts
    ToastSnipTitle => "Screenshot copied to clipboard";
    ToastSnipBody => "Select here to mark up and share.";
    ToastSnipSavedBody => "Automatically saved to screenshots folder.";
    ToastSaveFailedTitle => "Screenshot wasn't automatically saved";
    ToastSaveFailedBody => "Your screenshot was still copied to the clipboard.";
    ToastVideoTitle => "Screen recording saved";
    ToastVideoBody => "Select here to view and share.";

    // Settings page
    Settings => "Settings";
    SecSnipping => "Snipping";
    AutoCopy => "Automatically copy changes";
    AutoCopyShotSub => "Edits to your screenshot are automatically copied to your clipboard";
    AutoSaveShots => "Automatically save original screenshots";
    ShotsSavedTo => "Screenshots are saved to";
    Change => "Change";
    OpenFolder => "Open folder";
    AskSaveShots => "Ask to save edited screenshots";
    MultiWindows => "Multiple windows";
    MultiWindowsSub => "Open new screenshots in different windows";
    AddBorder => "Add border to each screenshot";
    BorderColor => "Color";
    BorderThickness => "Thickness";
    Hdr => "HDR screenshot color corrector";
    HdrSub => "Adjusts colors for screenshots taken on HDR monitors";
    SecRecording => "Screen recording";
    AutoCopyRecSub => "Edits to your screen recording are automatically copied to your clipboard";
    AutoSaveRecs => "Automatically save original screen recordings";
    RecsSavedTo => "Screen recordings are saved to";
    AskSaveRecs => "Ask to save edited screen recordings";
    MicDefault => "Include microphone input by default when a screen recording starts";
    SysAudioDefault => "Include system audio by default when a screen recording starts";
    SecShortcuts => "Shortcuts";
    PrintScreen => "Use the Print screen key to open SnipLite";
    ChangeInWindows => "Change in Windows settings";
    SecAppearance => "Appearance";
    AppTheme => "App theme";
    Light => "Light";
    Dark => "Dark";
    UseSystem => "Use system setting";
    AboutApp => "About this app";
    SendFeedback => "Send feedback";
    License => "License";
    SourceCode => "Source code";
    Unaffiliated => "Not affiliated with Microsoft.";

    // Our additions: recording quality
    RecQuality => "Recording quality";
    RecQualitySub => "Resolution, frame rate and format of new screen recordings";
    Resolution => "Resolution";
    ResNative => "Same as screen";
    FrameRate => "Frame rate";
    Fps => "fps";
    VideoFormat => "Video format";
    Quality => "Quality";
    QStandard => "Standard";
    QHigh => "High";
    QMaximum => "Maximum";
    QCustom => "Custom bitrate";
    Bitrate => "Video bitrate (kbps)";
    AudioQuality => "Audio bitrate";
    ShowCursor => "Show mouse pointer in recordings";

    // Our additions: app behaviour
    SecStartup => "Startup and updates";
    StartAtLogin => "Start when I sign in";
    StartAtLoginSub => "Keeps the shortcut fast by having SnipLite ready in the background";
    CheckUpdates => "Check for updates";
    CheckUpdatesSub => "Once a day, asks GitHub for a newer release. Nothing else is sent.";
    DefaultHandler => "Open SnipLite with Windows + Shift + S";
    DefaultHandlerYes => "SnipLite is the screen snipping app";
    DefaultHandlerNo => "Another app handles screen snipping";
    DefaultHandlerNotYet => "Not set yet. Try again, or pick SnipLite in Settings > Apps > Default apps.";
    SetDefault => "Set as default";

    // Home page
    New => "New";
    PressToSnip => "to start a snip";
    PressToRecord => "to start a recording";
    Press => "Press";
    MoreOptions => "See more";
    NewTip => "New screenshot (Ctrl + N)";
    NewRecordTip => "New recording (Ctrl + N)";
    SnipMode => "Snip";
    RecordMode => "Record";
    SnippingMode => "Snipping mode";
    ModeRectangle => "Rectangle";
    ModeWindow => "Window";
    ModeFullscreen => "Full screen";
    ModeFreeform => "Freeform";
    Delay => "Delay";
    NoDelay => "No delay";
    DelaySeconds => "{0}-second delay";
    TextExtractor => "Text extractor";
    OpenFile => "Open file";

    // Win+Shift+S default: setup finish, first run, lost default (ours)
    HandlerInstalled => "SnipLite is installed";
    HandlerUpdated => "SnipLite is updated";
    HandlerFirstRun => "Open SnipLite with Win+Shift+S";
    HandlerLostTitle => "Win+Shift+S no longer opens SnipLite";
    HandlerAskBody => "Windows lets you choose which app opens Win+Shift+S and Print Screen.";
    HandlerLostBody => "Another app or a Windows update may have changed it.";
    HandlerAskSteps => "In the window that opens, select SnipLite, then Set default. You can switch back to Snipping Tool the same way.";
    HandlerMakeDefault => "Make Win+Shift+S open SnipLite";
    HandlerNotNow => "Not now";
    HandlerNeverAsk => "Don't ask again";
    HandlerWorking => "Waiting for Windows. Select SnipLite, then Set default.";
    HandlerDoneTitle => "Win+Shift+S opens SnipLite";
    HandlerDoneBody => "Press Win+Shift+S to try it.";
    HandlerNotYetTitle => "Not set yet";
    HandlerNotYetBody => "Win+Shift+S still opens another app. Try again, or pick SnipLite in Settings.";
    HandlerFallbackBody => "Settings is open. Select MS-SCREENCLIP, select SnipLite, then Set default.";
    HandlerTryAgain => "Try again";
    HandlerOpenSettings => "Open Settings";
    HandlerCheckAgain => "Check again";
    HandlerClose => "Close";
    HandlerToastTitle => "Win+Shift+S no longer opens SnipLite";
    HandlerToastBody => "Select Fix to set it back in one step.";
    HandlerToastFix => "Fix";

    // --- editor (strings for the editor window go below this line) ---
    // Editor toolbar
    EdPen => "Ballpoint pen";
    EdHighlighter => "Highlighter";
    EdEraser => "Eraser";
    EdStrokeEraser => "Stroke eraser";
    EdEraseAll => "Erase all mark-ups";
    EdErasedAll => "All mark-ups have been successfully erased.";
    EdShapes => "Shapes";
    EdAddText => "Add text";
    EdCrop => "Image crop";
    EdScanText => "Scan text";
    EdUndo => "Undo (Ctrl + Z)";
    EdUndoName => "Undo";
    EdRedo => "Redo (Ctrl + Y)";
    EdRedoName => "Redo";
    EdEditInPaint => "Edit in Paint";
    EdSaveTip => "Save as (Ctrl + S)";
    EdSaveAs => "Save as";
    EdCopyTip => "Copy (Ctrl + C)";
    EdCopy => "Copy";
    EdShare => "Share";
    EdZoom => "Zoom";
    EdZoom100 => "100%";
    EdZoomIn => "Zoom in";
    EdZoomOut => "Zoom out";
    EdFit => "Fit to window";
    EdShowRuler => "Show ruler";
    EdHideRuler => "Hide ruler";
    EdProtractor => "Protractor";
    EdVisualSearch => "Visual Search with Bing";
    EdOpenShotsFolder => "Open screenshots folder";
    EdPrint => "Print";
    EdColor => "Color";
    EdSize => "Size";
    EdThickness => "Thickness";
    EdTransparent => "Transparent";
    EdOpacity => "Opacity";
    // Shapes and text toolbars
    EdEmoji => "Emoji";
    EdSquare => "Square";
    EdOval => "Oval";
    EdLine => "Straight line";
    EdArrow => "Arrow";
    EdFill => "Fill";
    EdOutline => "Outline";
    EdFont => "Font";
    EdFontSize => "Font size";
    EdBold => "Bold (Ctrl + B)";
    EdItalic => "Italic (Ctrl + I)";
    EdUnderline => "Underline (Ctrl + U)";
    EdAlign => "Align text";
    EdAlignLeft => "Left";
    EdAlignCenter => "Center";
    EdAlignRight => "Right";
    EdTextColor => "Text color";
    EdTextHighlight => "Text highlight color";
    EdDelete => "Delete";
    EdRotateRight => "Rotate right 90°";
    EdRotateLeft => "Rotate left 90°";
    EdRotate180 => "Rotate 180°";
    // Crop
    EdApplyTip => "Apply (Enter)";
    EdApply => "Apply";
    EdCancelTip => "Cancel (Esc)";
    EdCancel => "Cancel";
    EdMinCrop => "Minimum crop size reached";
    // Text actions
    EdCopyAllText => "Copy all text";
    EdQuickRedact => "Quick redact";
    EdQuickRedactOptions => "Quick redact options";
    EdEmails => "Email addresses";
    EdPhones => "Phone numbers";
    EdRemoveRedactions => "Remove all redactions";
    EdEmailsRedacted => "{0} emails redacted.";
    EdPhonesRedacted => "{0} phone numbers redacted.";
    EdBothRedacted => "{0} phone numbers and {1} emails redacted.";
    EdRedactionsRemoved => "All redactions removed from image.";
    EdNothingToRedact => "There was no text to quick redact";
    EdNoText => "There was no text detected.";
    EdTooLarge => "This image is too large to scan for text.";
    EdTooSmall => "This image is too small to scan for text.";
    EdRedactWarning => "Make sure all sensitive info has been redacted.";
    EdTextCopied => "Text copied";
    EdCopied => "Copied to clipboard";
    EdFileSaved => "File saved";
    // QR codes
    EdOpenLink => "Open link";
    EdCopyLink => "Copy link";
    EdSendEmail => "Send email";
    EdCopyEmail => "Copy email";
    EdCallPhone => "Call phone number";
    EdCopyPhone => "Copy phone number";
    EdCopyText => "Copy text";
    EdQrDetected => "QR codes detected. {0}";
    EdNoQr => "No QR codes detected";
    // Unsaved changes
    EdSaveTitle => "Do you want to save your work?";
    EdSaveSubtitle => "There are unsaved changes.";
    EdSave => "Save";
    EdDontSave => "Don’t save";
    // Errors
    EdCopyFailed => "Couldn't copy that image.";
    EdSaveFailed => "Couldn’t save that image.";
    EdPrintFailed => "Failed to print.";
    EdOpenFailed => "Couldn't open this file";
    EdPaintFailed => "Couldn't open image in Paint";
    EdFolderFailed => "Couldn't open screenshots folder";
    EdShareDesc => "Share this snip";
    // Colour names (palette tooltips)
    ColBlack => "Black";
    ColWhite => "White";
    ColSilver => "Silver";
    ColGray => "Gray";
    ColDarkGray => "Dark gray";
    ColIronGray => "Iron gray";
    ColRed => "Red";
    ColRedOrange => "Red-orange";
    ColOrange => "Orange";
    ColGold => "Gold";
    ColYellow => "Yellow";
    ColGrassGreen => "Grass green";
    ColGreen => "Green";
    ColDarkGreen => "Dark green";
    ColTeal => "Teal";
    ColBlue => "Blue";
    ColIndigo => "Indigo";
    ColViolet => "Violet";
    ColPurple => "Purple";
    ColMagenta => "Magenta";
    ColBeige => "Beige";
    ColLightBrown => "Light brown";
    ColBrown => "Brown";
    ColDarkBrown => "Dark brown";
    ColPastelYellow => "Pastel yellow";
    ColPastelGreen => "Pastel green";
    ColPastelBlue => "Pastel blue";
    ColPastelPurple => "Pastel purple";
    ColPastelPink => "Pastel pink";
    ColPastelOrange => "Pastel orange";
    // Emoji names
    EmoThumbsUp => "thumbs up";
    EmoThumbsDown => "thumbs down";
    EmoHeart => "red heart";
    EmoFire => "fire";
    EmoStar => "star";
    EmoCheck => "check mark";
    EmoCross => "cross mark";
    EmoClap => "clapping hands";
    EmoEyes => "eyes";
    EmoJoy => "face with tears of joy";
    EmoSob => "loudly crying face";
    EmoOpenMouth => "face with open mouth";
    EmoSmile => "slightly smiling face";
    EmoFrown => "slightly frowning face";
    EmoHeartEyes => "smiling face with heart-eyes";
    EmoRaisedHands => "raising hands";
    Emo100 => "hundred points";
    EmoQuestion => "red question mark";
    // Recording player
    PlTrim => "Trim";
    PlTrimTip => "Video trim (Ctrl + E)";
    PlApply => "Apply";
    PlApplyTip => "Apply (Enter)";
    PlCancelTip => "Cancel (Esc)";
    PlSaveTip => "Save as (Ctrl + S)";
    PlCopyTip => "Copy (Ctrl + C)";
    PlCreateGif => "Create GIF";
    PlCreateGifTip => "Create GIF (Ctrl + G)";
    PlOpenFolder => "Open screen recordings folder";
    PlFolderFailed => "Couldn't open screen recordings folder";
    PlPlay => "Play";
    PlPause => "Pause";
    PlPlayVideo => "Play video";
    PlVolume => "Volume";
    PlVolumeSlider => "Volume slider";
    PlMuteTip => "Mute (M)";
    PlUnmuteTip => "Unmute (M)";
    PlStartHandle => "Start trim handle";
    PlEndHandle => "End trim handle";
    PlShareDesc => "Share this recording";
    PlGifQuality => "Quality";
    PlGifHigh => "High";
    PlGifHighMsg => "Larger file size with a clearer image";
    PlGifLow => "Low";
    PlGifLowMsg => "Smaller file size that's faster to export and copy";
    PlGifHighFps => "24 frames/second";
    PlGifLowFps => "12 frames/second";
    PlGifInfo => "Size info";
    PlGifSeconds => "{0} seconds";
    PlGifPixels => "{0} x {1} px";
    PlGifKb => "{0} KB";
    PlGifMb => "{0} MB";
    PlGifExport => "Export";
    PlGifCopy => "Copy";
    PlGifCancel => "Cancel";
    PlGifContinue => "Continue";
    PlGifExporting => "Exporting GIF";
    PlGifCopying => "Copying GIF";
    PlGifDone => "Done";
    PlGifTooLongTitle => "Export the first 30 seconds to GIF";
    PlGifTooLongMsg => "Your GIF must be 30 seconds or less. Create a GIF using the first 30 seconds of your video.";
    PlGifErrorTitle => "Can't export this";
    PlGifErrorMsg => "Wait a bit, then try again. If this continues, send us your feedback.";
    PlGifGotIt => "Got it";
    PlGifFilter => "GIF";
    PlVideoFilter => "MPEG-4 video";
    PlTrimFailed => "Couldn't trim this video";
    PlOpenFailed => "Couldn't play this video";

    // --- overlay (strings for capture overlay modes go below this line) ---
    OvSnipArea => "Snipping area";
    OvRecordArea => "Recording area";
    OvQuickMarkupTip => "Quick markup (Ctrl + E)";
    OvColorPicker => "Color picker";
    OvTextExtractor => "Text extractor";
    OvCloseTip => "Close (Esc)";
    OvBackTip => "Back to main screen capture controls";
    OvFormatTip => "Default color format";
    OvCopyAllText => "Copy all text";
    OvCopyAllTextTip => "Copy all text in the selected area";
    OvCopySelectedText => "Copy selected text";
    OvColorFormat => "Color format";
    OvMoreOptions => "More options";
    OvCancelTip => "Cancel (Esc)";
    OvAutoCopyText => "Automatically copy text";
    OvRemoveLineBreaks => "Remove line breaks";
    OvCapture => "Capture";
    OvSaveTo => "Save to";
    OvCopyOnly => "Copy only";
    OvShare => "Share";
    OvText => "Add text";
    OvTextPlaceholder => "Add text";
    OvFont => "Font";
    OvFontSize => "Font size";
    OvBold => "Bold (Ctrl + B)";
    OvItalic => "Italic (Ctrl + I)";
    OvUnderline => "Underline (Ctrl + U)";
    OvAlign => "Align text";
    OvAlignLeft => "Left";
    OvAlignCenter => "Center";
    OvAlignRight => "Right";
    OvTextColor => "Text color";
    OvTextHighlight => "Text highlight color";
    OvPen => "Ballpoint pen";
    OvHighlighter => "Highlighter";
    OvEraser => "Eraser";
    OvShapes => "Shapes";
    OvSquare => "Square";
    OvOval => "Oval";
    OvLine => "Straight line";
    OvArrow => "Arrow";
    OvUndoTip => "Undo (Ctrl + Z)";
    OvRedoTip => "Redo (Ctrl + Y)";
    OvDiscardTip => "Discard screenshot (Esc)";
    OvColorCopied => "Color copied";
    OvColorCopyFailed => "Couldn't copy that color.";
    OvTextCopied => "Text copied";
    OvTextCopyFailed => "Couldn't copy that text.";
    OvNoText => "There was no text detected";
    OvTooSmall => "This region is too small to scan for text";
    OvDrawRegion => "Draw a region to copy text";
    OvShotCopied => "Screenshot copied";
    OvShotSaved => "Screenshot saved";
    OvCopy => "Copy";
    OvSelectAll => "Select all";
    OvTipTitle => "Annotate live on your screen";
    OvTipSubtitle => "Quick markup lets you draw on your screen in real time.";
    OvGotIt => "Got it";
    OvNoWindows => "There are no windows to select";
    OvRecHelper => "Draw a shape to select recording area";
    OvRecStart => "Start";
    OvRecStartTip => "Start recording";
    OvMicMute => "Mute microphone";
    OvMicUnmute => "Unmute microphone";
    OvMute => "Mute";
    OvSysMute => "Mute system audio";
    OvSysUnmute => "Unmute system audio";
    OvRecCancelTip => "Cancel recording (Esc)";

    // --- packaging (installer, updates) ---
    UpdateTitle => "SnipLite {v} is available";
    UpdateBody => "Select here to open the release page.";
    InstallFailed => "SnipLite couldn't be installed. The previous version, if any, was kept.";
    SetupBusy => "SnipLite is recording or has unsaved work open. Finish or save it, then select Retry.";
    SetupRunning => "Another SnipLite setup is running. Wait for it to finish.";
    SetupDowngrade => "SnipLite {installed} is already installed. This setup is the older {this}, so nothing was changed.";
    UninstallFailed => "SnipLite couldn't be removed completely.";
    UninstallDone => "SnipLite was removed. Win+Shift+S and Print Screen go back to the app Windows picks next, usually Snipping Tool. If Windows asks which app to use, choose Snipping Tool.";
    XamlFailed => "SnipLite can't open this window: the Microsoft.UI.Xaml 2.8 framework package is missing or failed to load. Win+Shift+S still works.\n\nOpen the instructions?";
    WinUiMissing => "SnipLite is installed, but the Microsoft.UI.Xaml 2.8 framework package was not found. Win+Shift+S works without it; the main window, editor and settings do not.\n\nOpen the instructions?";

    // SnipLite additions: toast actions and hybrid global hotkeys
    ToastOpenFolder => "Open folder";
    ToastEdit => "Edit";
    ToastOpen => "Open";
    HotkeyPrtScn => "Use Print Screen key directly";
    HotkeyPrtScnSub => "Global hotkey fallback for Windows 10 (opens rectangle snip immediately)";
    HotkeyRecord => "Use Win + Shift + R for recording";
    HotkeyRecordSub => "Opens the capture overlay directly in recording mode";
    HotkeyText => "Use Win + Shift + T for text extractor";
    HotkeyTextSub => "Opens the capture overlay directly in offline OCR mode";
    UpdatesDisabledSub => "Disabled in this local SnipLite build (zero network traffic)";
    BasedOn => "MIT License · Based on gravesnip by LoreanXavier · Not affiliated with Microsoft.";
}
