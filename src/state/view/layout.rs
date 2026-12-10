use crate::types::Rect;

#[derive(Clone, Copy)]
pub struct ViewLayout {
    pub gutter: Rect,
    pub mode_line: Rect,
    pub content: Rect,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Layout {
    pub hide_gutter: bool,
    // FIXME: should this also just be a flag?
    pub mode_line: usize,
    pub hide_replacements: bool,
}

impl Default for Layout {
    fn default() -> Self { Self { hide_gutter: false, mode_line: 1, hide_replacements: false } }
}
