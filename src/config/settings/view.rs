mod replacements;

use serde::Deserialize;

use crate::config::settings::view::replacements::ReplacementsPatch;
use crate::state::ViewStoreTypes::ModeLineSettings;
use crate::state::ViewStoreTypes::TabWidth;
use crate::state::ViewStoreTypes::ViewSettings;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::config) struct ViewSettingsPatch {
    tab_width: Option<TabWidth>,
    gutter: Option<bool>,
    rulers: Option<Vec<usize>>,
    #[serde(default)]
    mode_line: ModeLineSettings,
    #[serde(default)]
    replacements: ReplacementsPatch,
}

impl ViewSettingsPatch {
    pub(in crate::config) fn apply(self, mut base: ViewSettings) -> ViewSettings {
        if let Some(tab_width) = self.tab_width {
            base.tab_width = tab_width;
        }
        if let Some(gutter) = self.gutter {
            base.gutter = gutter;
        }
        if let Some(rulers) = self.rulers {
            base.rulers = rulers;
        }

        if let Some(left) = self.mode_line.left {
            base.mode_line.left = Some(left);
        }
        if let Some(right) = self.mode_line.right {
            base.mode_line.right = Some(right);
        }

        self.replacements.apply(&mut base.replacements);

        base
    }
}
