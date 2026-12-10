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
    FindFile,
    SelectDoc,
    SelectTheme,
    Jump,
    Create,
    Rename,
    Delete,
    DeleteRecursive,
    Select,
    FocusWindow(Motion),
    IncreaseWindow,
    DecreaseWindow,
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
            Self::FindFile => "Open the file selector",
            Self::SelectDoc => "Open the document selector",
            Self::SelectTheme => "Open the theme selector",
            Self::Jump => "Jump to a line",
            Self::Create => "Create a file or directory",
            Self::Rename => "Rename the file or directory",
            Self::Delete => "Delete the file or empty directory",
            Self::DeleteRecursive => "Delete the directory recursively",
            Self::Select => "Open the file or directory",
            Self::FocusWindow(_) => "Focus the window",
            Self::IncreaseWindow => "Increase the window size",
            Self::DecreaseWindow => "Decrease the window size",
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
