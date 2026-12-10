use std::fmt;

use crate::modes::common;
use crate::types::CommandSynopsis;
use crate::types::Motion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Move(Motion),
    Yank(Motion),
    YankLine,
    ScrollView(Motion),
    NextMatch,
    PrevMatch,
    Replace,
    ReplaceAll,
    UndoAll,
    HotRedoAll,
    SaveAll,
    FindFile,
    SelectDoc,
    SelectTheme,
    Jump,
    Select,
    FocusWindow(Motion),
    IncreaseWindow,
    DecreaseWindow,
    EnterDirMode,
    EnterManageMode,
    ShowKeybinds,
    EnterVisualMode,
    EnterVisualLineMode,
    EnterSearchMode,
    ShowGrep,
    EnterGrepMode,
    EnterGrepModeInDir,
    Quit,
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { common::fmt_cmd(self, f) }
}

impl CommandSynopsis for Cmd {
    fn synopsis(&self) -> &'static str {
        match self {
            Self::Move(_) => "Move the cursor with the motion",
            Self::Yank(_) => "Yank the motion",
            Self::YankLine => "Yank the line",
            Self::ScrollView(_) => "Scroll the view",
            Self::NextMatch => "Jump to the next match",
            Self::PrevMatch => "Jump to the previous match",
            Self::Replace => "Replace the current match",
            Self::ReplaceAll => "Replace all matches",
            Self::UndoAll => "Undo replacements",
            Self::HotRedoAll => "Redo replacements",
            Self::SaveAll => "Save all modified files",
            Self::FindFile => "Open the file selector",
            Self::SelectDoc => "Open the document selector",
            Self::SelectTheme => "Open the theme selector",
            Self::Jump => "Jump to a line",
            Self::Select => "Open the selected search result",
            Self::FocusWindow(_) => "Focus the window",
            Self::IncreaseWindow => "Increase the window size",
            Self::DecreaseWindow => "Decrease the window size",
            Self::EnterDirMode => "Open the directory viewer",
            Self::EnterManageMode => "Open the document and view manager",
            Self::ShowKeybinds => "Open the keybind viewer",
            Self::EnterVisualMode => "Start a selection",
            Self::EnterVisualLineMode => "Start a linewise selection",
            Self::EnterSearchMode => "Search the current document",
            Self::ShowGrep => "Open the grep results",
            Self::EnterGrepMode => "Search the current working directory",
            Self::EnterGrepModeInDir => "Search a directory",
            Self::Quit => "Quit fed",
        }
    }
}
