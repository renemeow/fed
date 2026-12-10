use std::fmt;

use crate::modes::common;
use crate::types::CommandSynopsis;
use crate::types::Motion;
use crate::types::RectSplit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Move(Motion),
    CreateCursors(Motion),
    Yank(Motion),
    YankLine,
    ScrollView(Motion),
    FindFile,
    SelectDoc,
    SelectTheme,
    Jump,
    SplitWindow(RectSplit),
    FocusWindow(Motion),
    IncreaseWindow,
    DecreaseWindow,
    EnterManageMode,
    EnterDirMode,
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
            Self::CreateCursors(Motion::Down) => "Add cursors on the line below",
            Self::CreateCursors(Motion::Up) => "Add cursors on the line above",
            Self::CreateCursors(_) => "Add cursors with the motion",
            Self::Yank(_) => "Yank the motion",
            Self::YankLine => "Yank the line",
            Self::ScrollView(_) => "Scroll the view",
            Self::FindFile => "Open the file selector",
            Self::SelectDoc => "Open the document selector",
            Self::SelectTheme => "Open the theme selector",
            Self::Jump => "Jump to a line",
            Self::SplitWindow(_) => "Split the window",
            Self::FocusWindow(_) => "Focus the window",
            Self::IncreaseWindow => "Increase the window size",
            Self::DecreaseWindow => "Decrease the window size",
            Self::EnterManageMode => "Open the document and view manager",
            Self::EnterDirMode => "Open the directory viewer",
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
