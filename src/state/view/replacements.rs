#[derive(Clone, PartialEq, Eq)]
pub struct Replacements {
    pub space: Option<char>,
    pub tab: Option<(char, char)>,
    pub newline: Option<char>,
    pub carriage_return: Option<char>,
}

impl Replacements {
    pub const NONE: Self = Self { space: None, tab: None, newline: None, carriage_return: None };
}

impl Default for Replacements {
    fn default() -> Self {
        Self {
            space: Some('·'),
            tab: Some(('›', '—')),
            newline: Some('¬'),
            carriage_return: Some('␍'),
        }
    }
}
