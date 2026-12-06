use std::collections::HashMap;
use std::fmt::Debug;
use std::fmt::Display;

use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;
use crossterm::event::KeyModifiers;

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
        for (modifier, name) in [
            (KeyModifiers::CONTROL, "C"),
            (KeyModifiers::ALT, "A"),
            (KeyModifiers::SHIFT, "S"),
            (KeyModifiers::SUPER, "Super"),
            (KeyModifiers::HYPER, "Hyper"),
            (KeyModifiers::META, "Meta"),
        ] {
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

impl<Command: Clone + Debug + Eq> KeymapBuilder<Command> {
    pub const fn new() -> Self { Self { bindings: Vec::new() } }

    pub fn bind_default(&mut self, chords: &[KeyChord], cmd: Command) {
        if let Some((_, sequences)) = self.bindings.iter_mut().find(|(curr, _)| *curr == cmd) {
            sequences.push(chords.to_vec());
        } else {
            self.bind(cmd, vec![chords.to_vec()]);
        }
    }

    /// An empty list unbinds the command.
    pub fn bind(&mut self, cmd: Command, sequences: Vec<Vec<KeyChord>>) {
        if let Some((_, curr)) = self.bindings.iter_mut().find(|(curr, _)| *curr == cmd) {
            *curr = sequences;
        } else {
            self.bindings.push((cmd, sequences));
        }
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
            return Err(format!("empty key sequence for {cmd:?}"));
        };

        let mut curr = root;
        for (idx, chord) in prefix.iter().enumerate() {
            match curr.entry(*chord).or_insert_with(|| KeyNode::Prefix(HashMap::new())) {
                KeyNode::Prefix(children) => curr = children,
                KeyNode::Leaf(existing) => {
                    let short = {
                        let sequence: &[KeyChord] = &sequence[..=idx];
                        sequence.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")
                    };
                    let long =
                        sequence.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ");

                    return Err(format!(
                        "{short:?} ({existing:?}) is a prefix of {long:?} ({cmd:?})"
                    ));
                }
            }
        }

        match curr.entry(*last) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(KeyNode::Leaf(cmd.clone()));
            }
            std::collections::hash_map::Entry::Occupied(entry) => {
                if let KeyNode::Leaf(existing) = entry.get() {
                    return Err(format!(
                        "duplicate binding {:?} for {existing:?} ({cmd:?})",
                        sequence.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "),
                    ));
                }
            }
        }

        Ok(())
    }
}

pub struct Keymap<Command: Clone> {
    root: HashMap<KeyChord, KeyNode<Command>>,
}

impl<Command: Clone> Keymap<Command> {
    pub fn parse(&self, chords: &[KeyChord]) -> ParseResult<Command> {
        let mut curr = &self.root;
        let mut target = None;

        for (idx, key_chord) in chords.iter().enumerate() {
            if let Some(node) = curr.get(key_chord) {
                if idx == chords.len() - 1 {
                    target = Some(node);
                } else if let KeyNode::Prefix(next_map) = node {
                    curr = next_map;
                } else {
                    return ParseResult::Invalid;
                }
            } else {
                return ParseResult::Invalid;
            }
        }

        match target {
            Some(KeyNode::Leaf(cmd)) => ParseResult::Exact(cmd.clone()),
            Some(KeyNode::Prefix(_)) => ParseResult::Prefix,
            None => ParseResult::Invalid,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapHelpBinding {
    pub sequence: String,
    pub command: String,
    pub synopsis: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapHelp {
    pub mode: &'static str,
    pub bindings: Vec<KeymapHelpBinding>,
}

impl<Command: Clone + Debug + CommandSynopsis> Keymap<Command> {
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
                    command: format!("{command:?}"),
                    synopsis: command.synopsis(),
                }),
                KeyNode::Prefix(children) => Self::collect_bindings(children, &sequence, bindings),
            }
        }
    }
}
