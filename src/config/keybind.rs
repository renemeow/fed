use std::collections::BTreeMap;
use std::fmt::Display;
use std::path::Path;

use serde::Deserialize;

use crate::config::file;
use crate::input_router::InputRouter;
use crate::types::KeyChord;
use crate::types::Keymap;
use crate::types::KeymapBuilder;

const MODES: [&str; 10] =
    ["mp", "picker", "search", "visual", "grep", "read", "manage", "dir", "insert", "normal"];

pub(super) fn load(path: &Path) -> Result<InputRouter, String> {
    fn parse(source: &str) -> Result<KeybindConfig, String> {
        let modes: BTreeMap<String, BTreeMap<String, Sequences>> =
            toml::from_str(source).map_err(|err| err.to_string())?;

        let mut overrides = BTreeMap::new();
        for (mode, cmds) in modes {
            if !MODES.contains(&mode.as_str()) {
                return Err(format!("unknown mode {mode}"));
            }

            let mut bindings = BTreeMap::new();
            for (cmd, seqs) in cmds {
                let seqs = seqs.parse().map_err(|err| format!("{mode}: {cmd}: {err}"))?;
                bindings.insert(cmd, seqs);
            }

            overrides.insert(mode, bindings);
        }

        Ok(KeybindConfig(overrides))
    }

    let overrides = file::read_optional(path, parse)?.unwrap_or_default();
    InputRouter::new(overrides).map_err(|err| format!("{}: {}", path.display(), err))
}

#[derive(Default)]
pub struct KeybindConfig(BTreeMap<String, BTreeMap<String, Vec<Vec<KeyChord>>>>);

impl KeybindConfig {
    pub fn build_keymap<Command: Clone + Display + Eq>(
        &mut self, mode: &str, mut defaults: KeymapBuilder<Command>,
    ) -> Result<Keymap<Command>, String> {
        if let Some(overrides) = self.0.remove(mode) {
            for (label, sequences) in overrides {
                defaults.bind(&label, sequences).map_err(|err| format!("{mode}: {err}"))?;
            }
        }

        defaults.finalize(mode)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Sequences {
    Single(String),
    Multiple(Vec<String>),
}

impl Sequences {
    fn parse(self) -> Result<Vec<Vec<KeyChord>>, String> {
        match self {
            Self::Single(sequence) if sequence.trim().is_empty() => Ok(Vec::new()),
            Self::Single(sequence) => Ok(vec![Self::parse_sequence(&sequence)?]),
            Self::Multiple(sequences) => {
                sequences.iter().map(|seq| Self::parse_sequence(seq)).collect()
            }
        }
    }

    fn parse_sequence(seq: &str) -> Result<Vec<KeyChord>, String> {
        let chords =
            seq.split_whitespace().map(KeyChord::parse_token).collect::<Result<Vec<_>, _>>()?;

        if chords.is_empty() {
            return Err("empty sequence".to_string());
        }

        Ok(chords)
    }
}
