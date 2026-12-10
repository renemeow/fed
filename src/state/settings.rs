use std::collections::HashMap;
use std::path::Path;

#[derive(Default)]
pub struct Settings<T> {
    pub base: T,
    pub ext: HashMap<String, T>,
}

impl<T> Settings<T> {
    pub fn new(base: T) -> Self { Self { base, ext: HashMap::new() } }

    pub fn ext(&self, path: Option<&Path>) -> &T {
        path.and_then(Path::extension)
            .and_then(|ext| ext.to_str())
            .and_then(|ext| self.ext.get(ext))
            .unwrap_or(&self.base)
    }
}
