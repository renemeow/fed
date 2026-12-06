use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::insert::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;

pub fn default_bindings() -> KeymapBuilder<Cmd> {
    let mut bindings = KeymapBuilder::new();

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Up, KeyModifiers::empty())], Cmd::Move(Motion::Up));
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Down, KeyModifiers::empty())],
        Cmd::Move(Motion::Down),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Left, KeyModifiers::empty())],
        Cmd::Move(Motion::Left),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Right, KeyModifiers::empty())],
        Cmd::Move(Motion::Right),
    );

    bindings.bind_default(
        &[KeyChord::new(KeyCode::PageUp, KeyModifiers::empty())],
        Cmd::Move(Motion::PageUp),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::PageDown, KeyModifiers::empty())],
        Cmd::Move(Motion::PageDown),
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
        &[KeyChord::new(KeyCode::Down, KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Down),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Up, KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Up),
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

    bindings.bind_default(&[KeyChord::new(KeyCode::Enter, KeyModifiers::empty())], Cmd::Newline);
    bindings.bind_default(&[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())], Cmd::Tab);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL)], Cmd::SaveDoc);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::SaveDocAs,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('f'), KeyModifiers::CONTROL)], Cmd::FindFile);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::CONTROL)], Cmd::SelectDoc);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('t'), KeyModifiers::CONTROL)],
        Cmd::SelectTheme,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('i'), KeyModifiers::CONTROL)],
        Cmd::ToggleIndentation,
    );

    bindings.bind_default(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Escape);

    bindings
}
