use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::motions::MOTIONS;
use crate::modes::normal::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;
use crate::types::RectSplit;

pub fn default_bindings() -> KeymapBuilder<Cmd> {
    let mut bindings = KeymapBuilder::new();

    for (chord, motion) in MOTIONS {
        bindings.bind_default(&[chord], Cmd::Move(motion));
        bindings.bind_default(
            &[KeyChord::new(KeyCode::Char('d'), KeyModifiers::empty()), chord],
            Cmd::Delete(motion),
        );
        bindings.bind_default(
            &[KeyChord::new(KeyCode::Char('c'), KeyModifiers::empty()), chord],
            Cmd::Change(motion),
        );
        bindings.bind_default(
            &[KeyChord::new(KeyCode::Char('y'), KeyModifiers::empty()), chord],
            Cmd::Yank(motion),
        );
    }
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('d'), KeyModifiers::empty()),
            KeyChord::new(KeyCode::Char('d'), KeyModifiers::empty()),
        ],
        Cmd::DeleteLine,
    );
    bindings.bind_default(
        &[
            KeyChord::new(KeyCode::Char('c'), KeyModifiers::empty()),
            KeyChord::new(KeyCode::Char('c'), KeyModifiers::empty()),
        ],
        Cmd::ChangeLine,
    );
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

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('u'), KeyModifiers::empty())], Cmd::Undo);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('U'), KeyModifiers::SHIFT)], Cmd::HotRedo);

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('a'), KeyModifiers::empty())], Cmd::Append);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('A'), KeyModifiers::SHIFT)],
        Cmd::AppendEndOfLine,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('o'), KeyModifiers::empty())],
        Cmd::InsertLineBelow,
    );
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('O'), KeyModifiers::SHIFT)],
        Cmd::InsertLineAbove,
    );

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('j'), KeyModifiers::ALT)], Cmd::SwapLineDown);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('k'), KeyModifiers::ALT)], Cmd::SwapLineUp);

    bindings.bind_default(&[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())], Cmd::Indent);
    bindings.bind_default(&[KeyChord::new(KeyCode::BackTab, KeyModifiers::SHIFT)], Cmd::Dedent);

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('p'), KeyModifiers::empty())], Cmd::Paste);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('x'), KeyModifiers::empty())], Cmd::DeleteChar);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('r'), KeyModifiers::empty())], Cmd::Replace);

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('n'), KeyModifiers::CONTROL)], Cmd::NewDoc);
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL)], Cmd::SaveDoc);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('s'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::SaveDocAs,
    );
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('r'), KeyModifiers::CONTROL)], Cmd::Reload);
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
        &[KeyChord::new(KeyCode::Char('i'), KeyModifiers::empty())],
        Cmd::EnterInsertMode,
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
