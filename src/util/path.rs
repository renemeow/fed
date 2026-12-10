use std::path::Path;
use std::path::PathBuf;

pub fn normalize<P: AsRef<Path>>(path: P) -> PathBuf {
    let path = path.as_ref();
    path.canonicalize().unwrap_or_else(|_| path.absolute().unwrap_or_else(|_| path.to_path_buf()))
}

pub fn stem(path: &Path) -> Option<&str> {
    path.file_stem().and_then(|stem| stem.to_str()).filter(|stem| !stem.trim().is_empty())
}
