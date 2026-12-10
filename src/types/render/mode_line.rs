use serde::Deserialize;
use serde::Deserializer;
use serde::de;

use crate::state::DocStoreEntry;
use crate::state::DocStoreTypes;
use crate::state::State;
use crate::state::ViewId;
use crate::state::ViewStoreEntry;
use crate::state::ViewStoreTypes;
use crate::types::Face;
use crate::util;

#[derive(Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ModeLineWidget {
    Focused {
        #[serde(default)]
        face: Face,
    },
    DocMode {
        #[serde(default)]
        face: Face,
    },
    ViewMode {
        #[serde(default)]
        face: Face,
    },
    ReadWrite {
        #[serde(default)]
        face: Face,
    },
    FilePath {
        #[serde(default)]
        face: Face,
    },
    CursorPos {
        #[serde(default)]
        face: Face,
    },
    SearchMatches {
        #[serde(default)]
        face: Face,
    },
    Text {
        #[serde(deserialize_with = "parse_text")]
        text: String,
        #[serde(default)]
        face: Face,
    },
    #[serde(skip)]
    Custom(fn(&State, &ViewStoreEntry, &DocStoreEntry) -> (String, Face)),
}

fn parse_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.chars().any(char::is_control) {
        return Err(de::Error::custom("mode line text must not contain control characters"));
    }

    Ok(text)
}

impl ModeLineWidget {
    pub fn render(
        &self, s: &State, view: ViewId, vse: &ViewStoreEntry, dse: &DocStoreEntry,
    ) -> (String, Face) {
        match self {
            Self::Focused { face } => {
                let mut mode_face = if s.active_views().is_some_and(|v| v.contains(&view)) {
                    s.theme.error_whitespace
                } else {
                    s.theme.mode_line
                };
                mode_face.merge(*face);

                ("[OA]".to_string(), mode_face)
            }
            Self::DocMode { face } => {
                let mut mode_face = match dse.mode {
                    DocStoreTypes::Mode::Grep => s.theme.search_match,
                    _ => s.theme.mode_line,
                };
                mode_face.merge(*face);

                (format!("[{}]", dse.mode.to_string().to_uppercase()), mode_face)
            }
            Self::ViewMode { face } => {
                let mut mode_face = match vse.mode() {
                    ViewStoreTypes::Mode::Search => s.theme.search_match,
                    ViewStoreTypes::Mode::Insert => s.theme.active_cursor,
                    ViewStoreTypes::Mode::Visual | ViewStoreTypes::Mode::VisualLine => {
                        s.theme.selection
                    }
                    ViewStoreTypes::Mode::Normal => s.theme.mode_line,
                };
                mode_face.merge(*face);

                (format!("[{}]", vse.mode().to_string().to_uppercase()), mode_face)
            }
            Self::ReadWrite { face } => {
                (if dse.read_only { "[R]".to_string() } else { "[RW]".to_string() }, *face)
            }
            Self::FilePath { face } => {
                dse.doc.path.as_ref().map(|p| p.display().to_string()).map_or_else(
                    || (format!("[SCRATCHPAD{}]", if dse.doc.modified { "*" } else { "" }), *face),
                    |path| (format!("[{path}{}]", if dse.doc.modified { "*" } else { "" }), *face),
                )
            }
            Self::CursorPos { face } => {
                let lines = dse.doc.data.line_count();
                let offset = vse.cursors.list.first().map_or(0, |c| c.offset);
                let y = dse.doc.data.line_idx_at_offset(offset);

                let (vom, _) = util::layout::vom(y, vse, dse);
                let x = vom.iter().find(|vo| vo.byte_start >= offset).map_or(0, |vo| vo.visual_x);

                (format!("[{}/{lines}:{} {}]", y + 1, x + 1, vse.cursors.list.len()), *face)
            }
            Self::SearchMatches { face } => {
                let Some(search) = &vse.search else {
                    return (String::new(), *face);
                };

                let total = if dse.mode == DocStoreTypes::Mode::Grep
                    && vse.mode() != ViewStoreTypes::Mode::Search
                {
                    s.p.grep.matches.len()
                } else {
                    search.matches.len()
                };
                let curr = search.last_match.map_or(0, |idx| idx.saturating_add(1)).min(total);

                (format!("[{curr}/{total}]"), *face)
            }
            Self::Text { text, face } => (text.clone(), *face),
            Self::Custom(f) => f(s, vse, dse),
        }
    }
}

pub struct ModeLineConfig {
    pub left: Vec<ModeLineWidget>,
    pub right: Vec<ModeLineWidget>,
}

impl Default for ModeLineConfig {
    fn default() -> Self {
        Self {
            left: vec![
                ModeLineWidget::Focused { face: Face::default() },
                ModeLineWidget::DocMode { face: Face::default() },
                ModeLineWidget::ViewMode { face: Face::default() },
                ModeLineWidget::ReadWrite { face: Face::default() },
                ModeLineWidget::FilePath { face: Face::default() },
            ],
            right: vec![
                ModeLineWidget::SearchMatches { face: Face::default() },
                ModeLineWidget::CursorPos { face: Face::default() },
            ],
        }
    }
}
