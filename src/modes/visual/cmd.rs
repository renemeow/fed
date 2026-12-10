use std::fmt;

use crate::modes::common;
use crate::types::CommandSynopsis;
use crate::types::Motion;
use crate::types::RectSplit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Move(Motion),
    CreateCursors(Motion),
    ScrollView(Motion),
    Delete,
    Change,
    Yank,
    Paste,
    SwapLineDown,
    SwapLineUp,
    Indent,
    Dedent,
    Sort,
    SortReverse,
    Align,
    AlignRepeated,
    EnterVisualMode,
    EnterVisualLineMode,
    EnterSearchMode,
    ShowGrep,
    EnterGrepMode,
    EnterGrepModeInDir,
    SaveDoc,
    SaveDocAs,
    FindFile,
    SelectDoc,
    SelectTheme,
    Jump,
    ToggleIndentation,
    SplitWindow(RectSplit),
    FocusWindow(Motion),
    IncreaseWindow,
    DecreaseWindow,
    EnterDirMode,
    EnterManageMode,
    ShowKeybinds,
    Quit,
    Escape,
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { common::fmt_cmd(self, f) }
}

impl CommandSynopsis for Cmd {
    fn synopsis(&self) -> &'static str {
        match self {
            Self::Move(_) => "Move the cursor with the motion",
            Self::CreateCursors(Motion::Down) => "Add cursors on the line below",
            Self::CreateCursors(Motion::Up) => "Add cursors on the line above",
            Self::CreateCursors(_) => "Add cursors with the motion",
            Self::ScrollView(_) => "Scroll the view",
            Self::Delete => "Delete the selection",
            Self::Change => "Change the selection",
            Self::Yank => "Yank the selection",
            Self::Paste => "Replace the selection with the clipboard",
            Self::SwapLineDown => "Swap the selected lines downwards",
            Self::SwapLineUp => "Swap the selected lines upwards",
            Self::Indent => "Indent the selected lines",
            Self::Dedent => "Dedent the selected lines",
            Self::Sort => "Sort the selected lines alphabetically",
            Self::SortReverse => "Sort the selected lines alphabetically in reverse",
            Self::Align => "Align the selected lines' contents",
            Self::AlignRepeated => "Align the selected lines' contents repeatedly",
            Self::EnterVisualMode => "Toggle the selection",
            Self::EnterVisualLineMode => "Toggle the linewise selection",
            Self::EnterSearchMode => "Search the selection",
            Self::ShowGrep => "Open the grep results",
            Self::EnterGrepMode => "Search the current working directory",
            Self::EnterGrepModeInDir => "Search a directory",
            Self::SaveDoc => "Save the document",
            Self::SaveDocAs => "Save the document as",
            Self::FindFile => "Open the file selector",
            Self::SelectDoc => "Open the document selector",
            Self::SelectTheme => "Open the theme selector",
            Self::Jump => "Jump to a line",
            Self::ToggleIndentation => "Toggle between tabs and spaces for indentation",
            Self::SplitWindow(_) => "Split the window",
            Self::FocusWindow(_) => "Focus the window",
            Self::IncreaseWindow => "Increase the window size",
            Self::DecreaseWindow => "Decrease the window size",
            Self::EnterDirMode => "Open the directory viewer",
            Self::EnterManageMode => "Open the document and view manager",
            Self::ShowKeybinds => "Open the keybind viewer",
            Self::Quit => "Quit fed",
            Self::Escape => "Exit visual mode",
        }
    }
}
