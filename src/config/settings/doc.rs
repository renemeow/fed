use serde::Deserialize;

use crate::state::DocStoreTypes::DocSettings;
use crate::state::DocStoreTypes::Indentation;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::config) struct DocSettingsPatch {
    indentation: Option<Indentation>,
}

impl DocSettingsPatch {
    pub(in crate::config) const fn apply(self, mut base: DocSettings) -> DocSettings {
        if let Some(indentation) = self.indentation {
            base.indentation = indentation;
        }

        base
    }
}
