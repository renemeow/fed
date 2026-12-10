mod file;
mod keybind;
mod language;
mod settings;
mod theme;

use std::env;
use std::path::Path;
use std::path::PathBuf;

pub use keybind::KeybindConfig;
use serde::Deserialize;

use crate::config::settings::DocSettingsPatch;
use crate::config::settings::ViewSettingsPatch;
use crate::input_router::InputRouter;
use crate::state::DocStoreTypes::DocSettings;
use crate::state::Settings;
use crate::state::ViewStoreTypes::ViewSettings;
use crate::types::Theme;
use crate::types::ThemeCatalog;

type Config = (ThemeCatalog, Theme, Settings<DocSettings>, Settings<ViewSettings>, InputRouter);

pub fn load() -> Result<Config, String> {
    let config_dir = |var| env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute());
    let Some(root) = config_dir("XDG_CONFIG_HOME")
        .or_else(|| config_dir("HOME").map(|home| home.join(".config")))
        .map(|config| config.join("fed"))
    else {
        return Ok((
            ThemeCatalog::default(),
            Theme::dark(),
            Settings::default(),
            Settings::default(),
            InputRouter::new(KeybindConfig::default())?,
        ));
    };

    let (theme, mut doc_settings, mut view_settings) = load_base_config(&root)?;
    let themes = theme::load(&root.join("themes"))?;

    let theme = theme.as_deref().unwrap_or(ThemeCatalog::DEFAULT_ID);
    let theme = themes
        .get(theme)
        .ok_or_else(|| {
            format!("{}: unknown theme \"{theme}\"", root.join("config.toml").display())
        })?
        .clone();

    language::load(&root.join("languages"), &mut doc_settings, &mut view_settings)?;
    let input_router = keybind::load(&root.join("keybinds.toml"))?;

    Ok((themes, theme, doc_settings, view_settings, input_router))
}

fn load_base_config(
    root: &Path,
) -> Result<(Option<String>, Settings<DocSettings>, Settings<ViewSettings>), String> {
    // Temporary helper struct for deserialization.
    #[derive(Default, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ConfigFile {
        theme: Option<String>,
        #[serde(default)]
        doc: DocSettingsPatch,
        #[serde(default)]
        view: ViewSettingsPatch,
    }

    let path = &root.join("config.toml");

    let ConfigFile { theme, doc, view } =
        file::read_optional(path, |s| toml::from_str(s).map_err(|err| err.to_string()))?
            .unwrap_or_default();

    let doc = doc.apply(DocSettings::default());
    let view = view.apply(ViewSettings::default());

    Ok((theme, Settings::new(doc), Settings::new(view)))
}
