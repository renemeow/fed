use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::motions::MOTIONS;
use crate::modes::search::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;
use crate::types::RectSplit;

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

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('j'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Down),
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('k'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::CreateCursors(Motion::Up),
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
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('c'), KeyModifiers::empty())],
        Cmd::CursorsBegin,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('C'), KeyModifiers::SHIFT)], Cmd::CursorsEnd);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('r'), KeyModifiers::empty())], Cmd::Replace);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('R'), KeyModifiers::SHIFT)], Cmd::ReplaceAll);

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

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('j'), KeyModifiers::CONTROL)], Cmd::Jump);

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('i'), KeyModifiers::CONTROL)],
        Cmd::ToggleIndentation,
    );

    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            KeyChord::new(KeyCode::Char('H'), KeyModifiers::SHIFT),
        ],
        Cmd::SplitWindow(RectSplit::Horizontal),
    );
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            KeyChord::new(KeyCode::Char('V'), KeyModifiers::SHIFT),
        ],
        Cmd::SplitWindow(RectSplit::Vertical),
    );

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

    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('f'), KeyModifiers::empty())],
        Cmd::EnterSearchMode,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::ALT)], Cmd::EnterDirMode);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('b'), KeyModifiers::ALT)],
        Cmd::EnterManageMode,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('h'), KeyModifiers::ALT)], Cmd::ShowKeybinds);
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

    bindings.bind_default(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Escape);

    bindings
}
