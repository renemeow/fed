use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::insert::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::Keymap;
use crate::types::Motion;

pub fn keymap() -> Keymap<Cmd> {
    let mut keymap = Keymap::new();

    keymap.bind(&[KeyChord::new(KeyCode::Up, KeyModifiers::empty())], Cmd::Move(Motion::Up));
    keymap.bind(&[KeyChord::new(KeyCode::Down, KeyModifiers::empty())], Cmd::Move(Motion::Down));
    keymap.bind(&[KeyChord::new(KeyCode::Left, KeyModifiers::empty())], Cmd::Move(Motion::Left));
    keymap.bind(&[KeyChord::new(KeyCode::Right, KeyModifiers::empty())], Cmd::Move(Motion::Right));

    keymap
        .bind(&[KeyChord::new(KeyCode::PageUp, KeyModifiers::empty())], Cmd::Move(Motion::PageUp));
    keymap.bind(
        &[KeyChord::new(KeyCode::PageDown, KeyModifiers::empty())],
        Cmd::Move(Motion::PageDown),
    );

    keymap
        .bind(&[KeyChord::new(KeyCode::Left, KeyModifiers::CONTROL)], Cmd::Move(Motion::PrevWord));
    keymap.bind(
        &[KeyChord::new(KeyCode::Right, KeyModifiers::CONTROL)],
        Cmd::Move(Motion::NextWordEnd),
    );

    keymap.bind(
        &[KeyChord::new(KeyCode::Down, KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Down),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Up, KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Up),
    );

    keymap.bind(&[KeyChord::new(KeyCode::Backspace, KeyModifiers::empty())], Cmd::Backspace);
    keymap.bind(&[KeyChord::new(KeyCode::Delete, KeyModifiers::empty())], Cmd::Delete);

    keymap.bind(
        &[KeyChord::new(KeyCode::Backspace, KeyModifiers::CONTROL)],
        Cmd::DeleteMotion(Motion::PrevWord),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Delete, KeyModifiers::CONTROL)],
        Cmd::DeleteMotion(Motion::NextWordEnd),
    );

    keymap.bind(&[KeyChord::new(KeyCode::Enter, KeyModifiers::empty())], Cmd::Newline);
    keymap.bind(&[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())], Cmd::Tab);
    keymap.bind(&[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL)], Cmd::SaveDoc);
    keymap.bind(
        &[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::SaveDocAs,
    );
    keymap.bind(&[KeyChord::new(KeyCode::Char('f'), KeyModifiers::CONTROL)], Cmd::FindFile);
    keymap.bind(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::CONTROL)], Cmd::SelectDoc);
    keymap.bind(&[KeyChord::new(KeyCode::Char('t'), KeyModifiers::CONTROL)], Cmd::SelectTheme);
    keymap
        .bind(&[KeyChord::new(KeyCode::Char('i'), KeyModifiers::CONTROL)], Cmd::ToggleIndentation);

    keymap.bind(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Escape);

    keymap
}
