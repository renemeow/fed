use crossterm::event::KeyCode;
use crossterm::event::KeyModifiers;

use crate::modes::motions::MOTIONS;
use crate::modes::visual::cmd::Cmd;
use crate::types::KeyChord;
use crate::types::KeymapBuilder;
use crate::types::Motion;
use crate::types::RectSplit;

pub fn default_bindings() -> KeymapBuilder<Cmd> {
    let mut bindings = KeymapBuilder::new();

    for (chord, motion) in MOTIONS {
        bindings.bind_default(&[chord], Cmd::Move(motion));
    }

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

    bindings.bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::empty())], Cmd::Delete);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('c'), KeyModifiers::empty())], Cmd::Change);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('y'), KeyModifiers::empty())], Cmd::Yank);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('p'), KeyModifiers::empty())], Cmd::Paste);

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('j'), KeyModifiers::ALT)], Cmd::SwapLineDown);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('k'), KeyModifiers::ALT)], Cmd::SwapLineUp);

    bindings.bind_default(&[KeyChord::new(KeyCode::Tab, KeyModifiers::empty())], Cmd::Indent);
    bindings.bind_default(&[KeyChord::new(KeyCode::BackTab, KeyModifiers::SHIFT)], Cmd::Dedent);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('a'), KeyModifiers::CONTROL)], Cmd::Align);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('a'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::AlignRepeated,
    );
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('o'), KeyModifiers::CONTROL)], Cmd::Sort);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('o'), KeyModifiers::CONTROL | KeyModifiers::SHIFT)],
        Cmd::SortReverse,
    );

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

    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('d'), KeyModifiers::ALT)], Cmd::EnterDirMode);
    bindings.bind_default(
        &[KeyChord::new(KeyCode::Char('b'), KeyModifiers::ALT)],
        Cmd::EnterManageMode,
    );
    bindings
        .bind_default(&[KeyChord::new(KeyCode::Char('h'), KeyModifiers::ALT)], Cmd::ShowKeybinds);
    bindings.bind_default(&[KeyChord::new(KeyCode::Char('q'), KeyModifiers::CONTROL)], Cmd::Quit);

    bindings.bind_default(&[KeyChord::new(KeyCode::Esc, KeyModifiers::empty())], Cmd::Escape);

    bindings
}
