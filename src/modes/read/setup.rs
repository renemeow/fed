use crate::state::DocId;
use crate::state::State;
use crate::state::ViewId;
use crate::types::Face;
use crate::types::render::ModeLineConfig;
use crate::types::render::ModeLineWidget;

pub fn dmode(s: &mut State, doc: DocId) { s.doc_store.get_mut(&doc).unwrap().read_only = true; }

pub fn vmode(s: &mut State, view: ViewId) {
    let vse = s.view_store.get_mut(&view).unwrap();
    let doc = s.index.view_to_doc(view).unwrap();

    vse.settings.clone_from(s.view_settings.ext(s.doc_store[&doc].doc.path.as_deref()));
    vse.layout.hide_gutter = true;
    vse.layout.hide_replacements = true;
    vse.mode_line_config = ModeLineConfig {
        left: vec![
            ModeLineWidget::Focused { face: Face::default() },
            ModeLineWidget::DocMode { face: Face::default() },
            ModeLineWidget::ViewMode { face: Face::default() },
            ModeLineWidget::ReadWrite { face: Face::default() },
        ],
        right: vec![
            ModeLineWidget::SearchMatches { face: Face::default() },
            ModeLineWidget::CursorPos { face: Face::default() },
        ],
    };
}
