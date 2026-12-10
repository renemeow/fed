use std::path::Path;

use serde::Deserialize;

use crate::config::file;
use crate::types::Face;
use crate::types::SyntaxTheme;
use crate::types::Theme;
use crate::types::ThemeCatalog;
use crate::util;

pub(super) fn load(dir: &Path) -> Result<ThemeCatalog, String> {
    let mut catalog = ThemeCatalog::default();

    for path in file::config_files(dir)? {
        let id = util::path::stem(&path)
            .ok_or_else(|| format!("{}: {}", path.display(), "expected a nonempty filename"))?
            .to_string();
        file::read(&path, |s| register(&mut catalog, id, s))?;
    }

    Ok(catalog)
}

// TODO: this needs to change once the new ts implementation is live.
fn register(catalog: &mut ThemeCatalog, id: String, source: &str) -> Result<(), String> {
    // Temporary helper structs for deserialization.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Config {
        metadata: Metadata,
        #[serde(default)]
        theme: ThemeFacesPatch,
        #[serde(default)]
        syntax: SyntaxFacesPatch,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Metadata {
        name: String,
        #[serde(default)]
        inherits: BaseTheme,
    }
    #[derive(Default, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum BaseTheme {
        #[default]
        Dark,
        Light,
    }
    #[derive(Default, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ThemeFacesPatch {
        default: Option<Face>,
        cursor: Option<Face>,
        active_cursor: Option<Face>,
        gutter: Option<Face>,
        mode_line: Option<Face>,
        ruler: Option<Face>,
        whitespace: Option<Face>,
        error_whitespace: Option<Face>,
        mp: Option<Face>,
        selection: Option<Face>,
        search_match: Option<Face>,
        dir_header: Option<Face>,
    }
    #[derive(Default, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct SyntaxFacesPatch {
        comment: Option<Face>,
        constant: Option<Face>,
        function: Option<Face>,
        keyword: Option<Face>,
        number: Option<Face>,
        operator: Option<Face>,
        punctuation: Option<Face>,
        string: Option<Face>,
        r#type: Option<Face>,
        variable: Option<Face>,
        #[serde(rename = "variable.member")]
        variable_member: Option<Face>,
        module: Option<Face>,
        label: Option<Face>,
        character: Option<Face>,
        boolean: Option<Face>,
    }

    let Config { metadata, theme, syntax } =
        toml::from_str(source).map_err(|err| err.to_string())?;

    let base = match metadata.inherits {
        BaseTheme::Dark => Theme::dark(),
        BaseTheme::Light => Theme::light(),
    };
    let theme = Theme {
        syntax: SyntaxTheme {
            comment: syntax.comment.unwrap_or(base.syntax.comment),
            constant: syntax.constant.unwrap_or(base.syntax.constant),
            function: syntax.function.unwrap_or(base.syntax.function),
            keyword: syntax.keyword.unwrap_or(base.syntax.keyword),
            number: syntax.number.unwrap_or(base.syntax.number),
            operator: syntax.operator.unwrap_or(base.syntax.operator),
            punctuation: syntax.punctuation.unwrap_or(base.syntax.punctuation),
            string: syntax.string.unwrap_or(base.syntax.string),
            r#type: syntax.r#type.unwrap_or(base.syntax.r#type),
            variable: syntax.variable.unwrap_or(base.syntax.variable),
            variable_member: syntax.variable_member.unwrap_or(base.syntax.variable_member),
            module: syntax.module.unwrap_or(base.syntax.module),
            label: syntax.label.unwrap_or(base.syntax.label),
            character: syntax.character.unwrap_or(base.syntax.character),
            boolean: syntax.boolean.unwrap_or(base.syntax.boolean),
        },
        default: theme.default.unwrap_or(base.default),
        cursor: theme.cursor.unwrap_or(base.cursor),
        active_cursor: theme.active_cursor.unwrap_or(base.active_cursor),
        gutter: theme.gutter.unwrap_or(base.gutter),
        mode_line: theme.mode_line.unwrap_or(base.mode_line),
        ruler: theme.ruler.unwrap_or(base.ruler),
        whitespace: theme.whitespace.unwrap_or(base.whitespace),
        error_whitespace: theme.error_whitespace.unwrap_or(base.error_whitespace),
        mp: theme.mp.unwrap_or(base.mp),
        selection: theme.selection.unwrap_or(base.selection),
        search_match: theme.search_match.unwrap_or(base.search_match),
        dir_header: theme.dir_header.unwrap_or(base.dir_header),
    };

    catalog.register(id, metadata.name, theme)
}
