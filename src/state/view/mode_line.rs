use serde::Deserialize;

use crate::types::render::ModeLineWidget;

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeLineSettings {
    pub left: Option<Vec<ModeLineWidget>>,
    pub right: Option<Vec<ModeLineWidget>>,
}
