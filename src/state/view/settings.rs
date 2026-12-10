use crate::state::ViewStoreTypes::ModeLineSettings;
use crate::state::ViewStoreTypes::Replacements;
use crate::state::ViewStoreTypes::TabWidth;

#[derive(Clone)]
pub struct ViewSettings {
    pub tab_width: TabWidth,
    pub gutter: bool,
    pub rulers: Vec<usize>,
    pub mode_line: ModeLineSettings,
    pub replacements: Replacements,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            tab_width: TabWidth::default(),
            gutter: true,
            rulers: vec![100],
            mode_line: ModeLineSettings::default(),
            replacements: Replacements::default(),
        }
    }
}
