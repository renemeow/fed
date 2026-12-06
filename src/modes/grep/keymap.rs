use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::grep::cmd::Cmd;
use crate::modes::motions::MOTIONS;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;

pub fn default_bindings() -> KeymapBuilder<Cmd> {
    let mut bindings = KeymapBuilder::new();

    for (chord, motion) in MOTIONS {
        bindings.bind_default(&[chord], Cmd::Move(motion));
        bindings.bind_default(
            &[KeyChord::new(KeyCode::Char('y'), KeyModifiers::empty()), chord],
            Cmd::Yank(motion),
        );
    }
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('y'), KeyModifiers::empty()),
            KeyChord::new(KeyCode::Char('y'), KeyModifiers::empty()),
        ],
        Cmd::YankLine,
    );

    for (ch, motion) in
        [('H', Motion::Left), ('J', Motion::Down), ('K', Motion::Up), ('L', Motion::Right)]
    {
        bindings.bind_default(
            &[KeyChord::new(KeyCode::Char(ch), KeyModifiers::SHIFT)],
            Cmd::ScrollView(motion),
        );
    }

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('n'), KeyModifiers::empty())], Cmd::NextMatch);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('N'), KeyModifiers::SHIFT)], Cmd::PrevMatch);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('r'), KeyModifiers::empty())], Cmd::Replace);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('R'), KeyModifiers::SHIFT)], Cmd::ReplaceAll);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('u'), KeyModifiers::empty())], Cmd::UndoAll);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('U'), KeyModifiers::SHIFT)], Cmd::HotRedoAll);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL)], Cmd::SaveAll);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('f'), KeyModifiers::CONTROL)], Cmd::FindFile);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::CONTROL)], Cmd::SelectDoc);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('t'), KeyModifiers::CONTROL)],
        Cmd::SelectTheme,
    );

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('j'), KeyModifiers::CONTROL)], Cmd::Jump);

    bindings.bind_default(&[KeyChord::new(KeyCode::Enter, KeyModifiers::NONE)], Cmd::Select);

    for (ch, motion) in
        [('h', Motion::Left), ('j', Motion::Down), ('k', Motion::Up), ('l', Motion::Right)]
    {
        bindings.bind_default(
            &[
                KeyChord::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
                KeyChord::new(KeyCode::Char(ch), KeyModifiers::empty()),
            ],
            Cmd::FocusWindow(motion),
        );
    }
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            KeyChord::new(KeyCode::Char('+'), KeyModifiers::empty()),
        ],
        Cmd::IncreaseWindow,
    );
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            KeyChord::new(KeyCode::Char('-'), KeyModifiers::empty()),
        ],
        Cmd::DecreaseWindow,
    );

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::ALT)], Cmd::EnterDirMode);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('b'), KeyModifiers::ALT)],
        Cmd::EnterManageMode,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('h'), KeyModifiers::ALT)], Cmd::ShowKeybinds);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('v'), KeyModifiers::empty())],
        Cmd::EnterVisualMode,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('V'), KeyModifiers::SHIFT)],
        Cmd::EnterVisualLineMode,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('f'), KeyModifiers::empty())],
        Cmd::EnterSearchMode,
    );
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('g'), KeyModifiers::ALT)], Cmd::ShowGrep);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('F'), KeyModifiers::SHIFT)],
        Cmd::EnterGrepMode,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('f'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::EnterGrepModeInDir,
    );

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('q'), KeyModifiers::CONTROL)], Cmd::Quit);

    bindings
}
