use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::picker::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::Keymap;
use crate::types::Motion;

pub fn keymap() -> Keymap<Cmd> {
    let mut keymap = Keymap::new();

    keymap.bind(&[KeyChord::new(KeyCode::Left, KeyModifiers::empty())], Cmd::Move(Motion::Left));
    keymap.bind(&[KeyChord::new(KeyCode::Right, KeyModifiers::empty())], Cmd::Move(Motion::Right));

    keymap
        .bind(&[KeyChord::new(KeyCode::Left, KeyModifiers::CONTROL)], Cmd::Move(Motion::PrevWord));
    keymap.bind(
        &[KeyChord::new(KeyCode::Right, KeyModifiers::CONTROL)],
        Cmd::Move(Motion::NextWordEnd),
    );

    keymap.bind(
        &[KeyChord::new(KeyCode::Char('h'), KeyModifiers::CONTROL)],
        Cmd::ScrollList(Motion::Left),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Char('l'), KeyModifiers::CONTROL)],
        Cmd::ScrollList(Motion::Right),
    );

    keymap.bind(
        &[KeyChord::new(KeyCode::Up, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::Up),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Down, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::Down),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::PageUp, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::PageUp),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::PageDown, KeyModifiers::empty())],
        Cmd::ChangeSelection(Motion::PageDown),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Char('k'), KeyModifiers::CONTROL)],
        Cmd::ChangeSelection(Motion::Up),
    );
    keymap.bind(
        &[KeyChord::new(KeyCode::Char('j'), KeyModifiers::CONTROL)],
        Cmd::ChangeSelection(Motion::Down),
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

    keymap
        .bind(&[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())], Cmd::Input("\t".to_string()));

    keymap.bind(&[KeyChord::new(KeyCode::Enter, KeyModifiers::empty())], Cmd::Select);
    keymap.bind(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Close);

    keymap
}
