use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::picker::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;

pub fn default_bindings() -> KeymapBuilder<Cmd> {
    let mut bindings = KeymapBuilder::new();

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Left, KeyModifiers::empty())],
        Cmd::Move(Motion::Left),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Right, KeyModifiers::empty())],
        Cmd::Move(Motion::Right),
    );

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Left, KeyModifiers::CONTROL)],
        Cmd::Move(Motion::PrevWord),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Right, KeyModifiers::CONTROL)],
        Cmd::Move(Motion::NextWordEnd),
    );

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('h'), KeyModifiers::CONTROL)],
        Cmd::ScrollList(Motion::Left),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('l'), KeyModifiers::CONTROL)],
        Cmd::ScrollList(Motion::Right),
    );

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Up, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::Up),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Down, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::Down),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::PageUp, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::PageUp),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::PageDown, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::PageDown),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('k'), KeyModifiers::CONTROL)],
        Cmd::ChangeSelection(Motion::Up),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('j'), KeyModifiers::CONTROL)],
        Cmd::ChangeSelection(Motion::Down),
    );

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Backspace, KeyModifiers::empty())], Cmd::Backspace);
    bindings.bind_default(&[KeyChord::new(KeyCode::Delete, KeyModifiers::empty())], Cmd::Delete);

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Backspace, KeyModifiers::CONTROL)],
        Cmd::DeleteMotion(Motion::PrevWord),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Delete, KeyModifiers::CONTROL)],
        Cmd::DeleteMotion(Motion::NextWordEnd),
    );

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())],
        Cmd::Input("\t".to_string()),
    );

    bindings.bind_default(&[KeyChord::new(KeyCode::Enter, KeyModifiers::empty())], Cmd::Select);
    bindings.bind_default(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Close);

    bindings
}
