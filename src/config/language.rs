use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

use crate::config::file;
use crate::config::settings::DocSettingsPatch;
use crate::config::settings::ViewSettingsPatch;
use crate::state::DocStoreTypes::DocSettings;
use crate::state::Settings;
use crate::state::ViewStoreTypes::ViewSettings;
use crate::util;

pub(super) fn load(
    dir: &Path, doc_settings: &mut Settings<DocSettings>,
    view_settings: &mut Settings<ViewSettings>,
) -> Result<(), String> {
    // Temporary helper structs for deserialization.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Files {
        exts: Vec<String>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Config {
        files: Files,
        #[serde(default)]
        doc: DocSettingsPatch,
        #[serde(default)]
        view: ViewSettingsPatch,
    }

    let mut ext_paths = HashMap::new();
    for path in file::config_files(dir)? {
        util::path::stem(&path)
            .ok_or_else(|| format!("{}: expected a nonempty filename", path.display()))?;

        let config: Config =
            file::read(&path, |s| toml::from_str(s).map_err(|err| err.to_string()))?;

        let doc = config.doc.apply(doc_settings.base);
        let view = config.view.apply(view_settings.base.clone());

        for ext in config.files.exts {
            if ext.is_empty() || ext.chars().any(|ch| !ch.is_alphanumeric()) {
                return Err(format!("{}: invalid file extension \"{ext}\"", path.display()));
            }

            if let Some(prev) = ext_paths.insert(ext.clone(), path.clone()) {
                return Err(format!(
                    "{}: {}",
                    path.display(),
                    format!("extension \"{ext}\" is already declared in {}", prev.display()),
                ));
            }

            doc_settings.ext.insert(ext.clone(), doc);
            view_settings.ext.insert(ext, view.clone());
        }
    }

    Ok(())
}
