use crate::state::DocStoreTypes;
use crate::state::State;
use crate::state::ViewId;
use crate::state::ViewStoreTypes;
use crate::types::Face;
use crate::types::render::ModeLineConfig;
use crate::types::render::ModeLineWidget;

pub fn setup(s: &mut State) {
    s.p.grep.doc = s.create_doc(None).unwrap();
    let dse = s.doc_store.get_mut(&s.p.grep.doc).unwrap();
    dse.mode = DocStoreTypes::Mode::Grep;
    dse.read_only = true;
    dse.max_cursors = Some(1);

    s.p.grep.view = s.create_view(s.p.grep.doc);
}

pub fn vmode(s: &mut State, view: ViewId) {
    let vse = s.view_store.get_mut(&view).unwrap();
    vse.layout =
        ViewStoreTypes::Layout { hide_gutter: false, mode_line: 1, hide_replacements: true };
    vse.mode_line_config = ModeLineConfig {
        left: vec![
            ModeLineWidget::Focused { face: Face::default() },
            ModeLineWidget::DocMode { face: Face::default() },
            ModeLineWidget::ViewMode { face: Face::default() },
        ],
        right: vec![ModeLineWidget::SearchMatches { face: Face::default() }],
    };
}
