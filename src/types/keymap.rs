use std::collections::HashMap;
use std::collections::hash_map;
use std::fmt::Display;

use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;
use crossterm::event::KeyModifiers;

use crate::util;

const MODIFIERS: [(KeyModifiers, &str); 6] = [
    (KeyModifiers::CONTROL, "C"),
    (KeyModifiers::ALT, "A"),
    (KeyModifiers::SHIFT, "S"),
    (KeyModifiers::SUPER, "Super"),
    (KeyModifiers::HYPER, "Hyper"),
    (KeyModifiers::META, "Meta"),
];

pub enum ParseResult<Command: Clone> {
    Exact(Command),
    Prefix,
    Invalid,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyChord {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyChord {
    pub const fn new(code: KeyCode, modifiers: KeyModifiers) -> Self { Self { code, modifiers } }

    pub fn parse_token(token: &str) -> Result<Self, String> {
        if let Some(ch) = util::text::is_next_printable(token) {
            return Ok(Self::new(KeyCode::Char(ch), KeyModifiers::NONE).normalize());
        }

        let body = token
            .strip_prefix('<')
            .and_then(|body| body.strip_suffix('>'))
            .ok_or_else(|| format!("invalid token \"{token}\""))?;
        let (flags, key) = Self::split_chord(body);

        let modifiers = match flags {
            Some(flags) => Self::parse_modifiers(flags, token)?,
            None => KeyModifiers::NONE,
        };
        let code = Self::parse_key_code(key)
            .ok_or_else(|| format!("unknown key \"{key}\" in \"{token}\""))?;

        Ok(Self::new(code, modifiers).normalize())
    }

    fn normalize(mut self) -> Self {
        if self.code == KeyCode::BackTab
            || matches!(self.code, KeyCode::Char(ch) if ch.is_uppercase())
        {
            self.modifiers.insert(KeyModifiers::SHIFT);
        }

        if self.modifiers.contains(KeyModifiers::SHIFT) {
            self.code = match self.code {
                KeyCode::Tab => KeyCode::BackTab,
                KeyCode::Char(ch)
                    if ch.is_ascii_lowercase()
                        && !self.modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    KeyCode::Char(ch.to_ascii_uppercase())
                }
                code => code,
            };
        }

        self
    }

    fn split_chord(body: &str) -> (Option<&str>, &str) {
        if body == "-" {
            (None, body)
        } else if let Some(flags) = body.strip_suffix("--") {
            (Some(flags), "-")
        } else if let Some((flags, key)) = body.rsplit_once('-') {
            (Some(flags), key)
        } else {
            (None, body)
        }
    }

    fn parse_modifiers(flags: &str, token: &str) -> Result<KeyModifiers, String> {
        let mut modifiers = KeyModifiers::NONE;
        for flag in flags.split('-') {
            let modifier = MODIFIERS
                .iter()
                .find_map(|&(modifier, name)| (name == flag).then_some(modifier))
                .ok_or_else(|| format!("unknown modifier \"{flag}\" in \"{token}\""))?;
            if modifiers.contains(modifier) {
                return Err(format!("duplicate modifier \"{flag}\" in \"{token}\""));
            }
            modifiers.insert(modifier);
        }

        Ok(modifiers)
    }

    fn parse_key_code(key: &str) -> Option<KeyCode> {
        if let Some(ch) = util::text::is_next_printable(key) {
            return Some(KeyCode::Char(ch));
        }
        if let Some(hex) = key.strip_prefix("U+") {
            return char::from_u32(u32::from_str_radix(hex, 16).ok()?).map(KeyCode::Char);
        }

        let code = match key {
            "Space" => KeyCode::Char(' '),
            "Backspace" => KeyCode::Backspace,
            "Enter" => KeyCode::Enter,
            "Left" => KeyCode::Left,
            "Right" => KeyCode::Right,
            "Up" => KeyCode::Up,
            "Down" => KeyCode::Down,
            "Home" => KeyCode::Home,
            "End" => KeyCode::End,
            "PageUp" => KeyCode::PageUp,
            "PageDown" => KeyCode::PageDown,
            "Tab" => KeyCode::Tab,
            "BackTab" => KeyCode::BackTab,
            "Delete" => KeyCode::Delete,
            "Insert" => KeyCode::Insert,
            "Esc" => KeyCode::Esc,
            "Null" => KeyCode::Null,
            "CapsLock" => KeyCode::CapsLock,
            "ScrollLock" => KeyCode::ScrollLock,
            "NumLock" => KeyCode::NumLock,
            "PrintScreen" => KeyCode::PrintScreen,
            "Pause" => KeyCode::Pause,
            "Menu" => KeyCode::Menu,
            "KeypadBegin" => KeyCode::KeypadBegin,
            _ => {
                let number: u8 = key.strip_prefix('F')?.parse().ok()?;
                if number == 0 {
                    return None;
                }
                KeyCode::F(number)
            }
        };

        Some(code)
    }
}

impl From<&KeyEvent> for KeyChord {
    fn from(event: &KeyEvent) -> Self { Self { code: event.code, modifiers: event.modifiers } }
}

impl Display for KeyChord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut modifiers = self.modifiers;

        match self.code {
            KeyCode::BackTab => modifiers.remove(KeyModifiers::SHIFT),
            KeyCode::Char(ch) if ch.is_uppercase() || ch.is_ascii_punctuation() => {
                modifiers.remove(KeyModifiers::SHIFT);
            }
            _ => {}
        }

        if let KeyCode::Char(ch) = self.code
            && modifiers.is_empty()
            && !ch.is_whitespace()
            && !ch.is_control()
        {
            return write!(f, "{ch}");
        }

        f.write_str("<")?;
        for (modifier, name) in MODIFIERS {
            if modifiers.contains(modifier) {
                write!(f, "{name}-")?;
            }
        }
        match self.code {
            KeyCode::Char(' ') => f.write_str("Space")?,
            KeyCode::Char(ch) if ch.is_control() || ch.is_whitespace() => {
                write!(f, "U+{:04X}", u32::from(ch))?;
            }
            KeyCode::Char(ch) => write!(f, "{ch}")?,
            KeyCode::F(number) => write!(f, "F{number}")?,
            KeyCode::Media(key) => write!(f, "Media{key:?}")?,
            KeyCode::Modifier(key) => write!(f, "{key:?}")?,
            code => write!(f, "{code:?}")?,
        }
        f.write_str(">")
    }
}

pub trait CommandSynopsis {
    fn synopsis(&self) -> &'static str;
}

#[derive(Clone)]
enum KeyNode<Command: Clone> {
    Leaf(Command),
    Prefix(HashMap<KeyChord, Self>),
}

pub struct KeymapBuilder<Command> {
    bindings: Vec<(Command, Vec<Vec<KeyChord>>)>,
}

impl<Command: Clone + Display + Eq> KeymapBuilder<Command> {
    pub const fn new() -> Self { Self { bindings: Vec::new() } }

    pub fn bind_default(&mut self, chords: &[KeyChord], cmd: Command) {
        if let Some((_, sequences)) = self.bindings.iter_mut().find(|(curr, _)| *curr == cmd) {
            sequences.push(chords.to_vec());
        } else {
            self.bindings.push((cmd, vec![chords.to_vec()]));
        }
    }

    pub fn bind(&mut self, label: &str, sequences: Vec<Vec<KeyChord>>) -> Result<(), String> {
        let mut matches = self.bindings.iter_mut().filter(|(cmd, _)| cmd.to_string() == label);

        let Some((_, current)) = matches.next() else {
            return Err(format!("unknown command \"{label}\""));
        };
        if matches.next().is_some() {
            return Err(format!("ambiguous command \"{label}\""));
        }
        *current = sequences;

        Ok(())
    }

    pub fn finalize(self, mode: &str) -> Result<Keymap<Command>, String> {
        let mut bindings: Vec<_> = self
            .bindings
            .iter()
            .flat_map(|(command, sequences)| sequences.iter().map(move |seq| (seq, command)))
            .collect();
        bindings.sort_by_key(|(sequence, _)| sequence.len());

        let mut root = HashMap::new();
        for (sequence, command) in bindings {
            Self::insert(&mut root, sequence, command).map_err(|err| format!("{mode}: {err}"))?;
        }

        Ok(Keymap { root })
    }

    fn insert(
        root: &mut HashMap<KeyChord, KeyNode<Command>>, sequence: &[KeyChord], cmd: &Command,
    ) -> Result<(), String> {
        let Some((last, prefix)) = sequence.split_last() else {
            return Err(format!("empty key sequence for {cmd}"));
        };

        let mut curr = root;
        for (idx, chord) in prefix.iter().enumerate() {
            match curr.entry(*chord).or_insert_with(|| KeyNode::Prefix(HashMap::new())) {
                KeyNode::Prefix(children) => curr = children,
                KeyNode::Leaf(existing) => {
                    let short = {
                        sequence[..=idx]
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    let long =
                        sequence.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ");

                    return Err(format!(
                        "\"{short}\" ({existing}) is a prefix of \"{long}\" ({cmd})"
                    ));
                }
            }
        }

        match curr.entry(*last) {
            hash_map::Entry::Vacant(entry) => {
                entry.insert(KeyNode::Leaf(cmd.clone()));
                Ok(())
            }
            hash_map::Entry::Occupied(entry) => match entry.get() {
                KeyNode::Leaf(existing) => Err(format!(
                    "duplicate binding \"{}\" for {existing} ({cmd})",
                    sequence.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "),
                )),
                KeyNode::Prefix(_) => unreachable!("key sequences are inserted shortest first"),
            },
        }
    }
}

pub struct Keymap<Command: Clone> {
    root: HashMap<KeyChord, KeyNode<Command>>,
}

impl<Command: Clone> Keymap<Command> {
    pub fn parse(&self, chords: &[KeyChord]) -> ParseResult<Command> {
        let Some((last, prefix)) = chords.split_last() else { return ParseResult::Invalid };

        let mut curr = &self.root;
        for chord in prefix {
            let Some(KeyNode::Prefix(children)) = curr.get(chord) else {
                return ParseResult::Invalid;
            };

            curr = children;
        }

        match curr.get(last) {
            Some(KeyNode::Leaf(cmd)) => ParseResult::Exact(cmd.clone()),
            Some(KeyNode::Prefix(_)) => ParseResult::Prefix,
            None => ParseResult::Invalid,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct KeymapHelpBinding {
    pub sequence: String,
    pub command: String,
    pub synopsis: &'static str,
}

#[derive(Clone, PartialEq, Eq)]
pub struct KeymapHelp {
    pub mode: &'static str,
    pub bindings: Vec<KeymapHelpBinding>,
}

impl<Command: Clone + Display + CommandSynopsis> Keymap<Command> {
    pub fn help(&self, mode: &'static str) -> KeymapHelp {
        let mut bindings = Vec::new();

        Self::collect_bindings(&self.root, "", &mut bindings);

        bindings.sort_by(|a, b| {
            a.command
                .cmp(&b.command)
                .then(a.sequence.cmp(&b.sequence))
                .then(a.synopsis.cmp(b.synopsis))
        });

        KeymapHelp { mode, bindings }
    }

    fn collect_bindings(
        nodes: &HashMap<KeyChord, KeyNode<Command>>, prefix: &str,
        bindings: &mut Vec<KeymapHelpBinding>,
    ) {
        for (chord, node) in nodes {
            let sequence =
                if prefix.is_empty() { chord.to_string() } else { format!("{prefix} {chord}") };

            match node {
                KeyNode::Leaf(command) => bindings.push(KeymapHelpBinding {
                    sequence,
                    command: command.to_string(),
                    synopsis: command.synopsis(),
                }),
                KeyNode::Prefix(children) => Self::collect_bindings(children, &sequence, bindings),
            }
        }
    }
}
