use std::fmt;

use crate::modes::common;
use crate::types::CommandSynopsis;
use crate::types::Motion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Input(String),
    Newline,
    Tab,
    Move(Motion),
    CreateCursors(Motion),
    Backspace,
    Delete,
    DeleteMotion(Motion),
    SaveDoc,
    SaveDocAs,
    FindFile,
    SelectDoc,
    SelectTheme,
    ToggleIndentation,
    Escape,
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { common::fmt_cmd(self, f) }
}

impl CommandSynopsis for Cmd {
    fn synopsis(&self) -> &'static str {
        match self {
            Self::Input(text) if text == "\t" => "Insert a tab",
            Self::Input(_) => "Insert text",
            Self::Newline => "Insert a newline",
            Self::Tab => "Insert indentation",
            Self::Move(Motion::PrevWord) => "Move to the previous word",
            Self::Move(Motion::NextWordEnd) => "Move to the next word end",
            Self::Move(_) => "Move the cursor with the motion",
            Self::CreateCursors(Motion::Down) => "Add cursors on the line below",
            Self::CreateCursors(Motion::Up) => "Add cursors on the line above",
            Self::CreateCursors(_) => "Add cursors with the motion",
            Self::Backspace => "Delete the character before the cursor",
            Self::Delete => "Delete the character under the cursor",
            Self::DeleteMotion(Motion::PrevWord) => "Delete the previous word",
            Self::DeleteMotion(Motion::NextWordEnd) => "Delete the next word",
            Self::DeleteMotion(_) => "Delete the motion",
            Self::SaveDoc => "Save the document",
            Self::SaveDocAs => "Save the document as",
            Self::FindFile => "Open the file selector",
            Self::SelectDoc => "Open the document selector",
            Self::SelectTheme => "Open the theme selector",
            Self::ToggleIndentation => "Toggle between tabs and spaces for indentation",
            Self::Escape => "Exit insert mode",
        }
    }
}
