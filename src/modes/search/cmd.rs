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
    NextMatch,
    PrevMatch,
    CursorsBegin,
    CursorsEnd,
    Replace,
    ReplaceAll,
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
    EnterSearchMode,
    EnterDirMode,
    EnterManageMode,
    ShowKeybinds,
    ShowGrep,
    EnterGrepMode,
    EnterGrepModeInDir,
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
            Self::Yank(_) => "Yank the motion",
            Self::YankLine => "Yank the line",
            Self::ScrollView(_) => "Scroll the view",
            Self::NextMatch => "Jump to the next match",
            Self::PrevMatch => "Jump to the previous match",
            Self::CursorsBegin => "Add cursors at the start of each match",
            Self::CursorsEnd => "Add cursors at the end of each match",
            Self::Replace => "Replace the current match",
            Self::ReplaceAll => "Replace all matches",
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
            Self::EnterSearchMode => "Search the current document",
            Self::EnterDirMode => "Open the directory viewer",
            Self::EnterManageMode => "Open the document and view manager",
            Self::ShowKeybinds => "Open the keybind viewer",
            Self::ShowGrep => "Open the grep results",
            Self::EnterGrepMode => "Search the current working directory",
            Self::EnterGrepModeInDir => "Search a directory",
            Self::Quit => "Quit fed",
            Self::Escape => "Exit search mode",
        }
    }
}
