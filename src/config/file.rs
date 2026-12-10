use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

pub(super) fn read<T>(
    path: &Path, parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    let source = fs::read_to_string(path).map_err(|err| format!("{}: {}", path.display(), err))?;
    parse(&source).map_err(|err| format!("{}: {}", path.display(), err))
}

pub(super) fn read_optional<T>(
    path: &Path, parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    match fs::read_to_string(path) {
        Ok(source) => parse(&source).map(Some).map_err(|err| format!("{}: {err}", path.display())),
        // Missing optional files are not an error.
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("{}: {err}", path.display())),
    }
}

pub(super) fn config_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("{}: {}", dir.display(), err)),
    };

    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("{}: {}", dir.display(), err))?;
        let path = entry.path();

        if path.extension().is_some_and(|ext| ext == "toml")
            && entry.file_type().map_err(|err| format!("{}: {}", path.display(), err))?.is_file()
        {
            paths.push(path);
        }
    }
    paths.sort();

    Ok(paths)
}
