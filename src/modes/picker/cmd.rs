use std::fmt;

use crate::modes::common;
use crate::types::CommandSynopsis;
use crate::types::Motion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Input(String),
    Move(Motion),
    Backspace,
    Delete,
    DeleteMotion(Motion),
    ChangeSelection(Motion),
    ScrollList(Motion),
    Select,
    Close,
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { common::fmt_cmd(self, f) }
}

impl CommandSynopsis for Cmd {
    fn synopsis(&self) -> &'static str {
        match self {
            Self::Input(text) if text == "\t" => "Insert a tab character",
            Self::Input(_) => "Insert text",
            Self::Move(Motion::PrevWord) => "Move to the previous word",
            Self::Move(Motion::NextWordEnd) => "Move to the next word end",
            Self::Move(_) | Self::ChangeSelection(Motion::PageUp | Motion::PageDown) => {
                "Move the cursor with the motion"
            }
            Self::Backspace => "Delete the character before the cursor",
            Self::Delete => "Delete the character under the cursor",
            Self::DeleteMotion(Motion::PrevWord) => "Delete the previous word",
            Self::DeleteMotion(Motion::NextWordEnd) => "Delete the next word",
            Self::DeleteMotion(_) => "Delete the motion",
            Self::ChangeSelection(Motion::Up) => "Move the selection up",
            Self::ChangeSelection(Motion::Down) => "Move the selection down",
            Self::ChangeSelection(_) => "Move the selection with the motion",
            Self::ScrollList(_) => "Scroll the list",
            Self::Select => "Select the current item",
            Self::Close => "Close the selector",
        }
    }
}
