use crate::state::DocStoreTypes;
use crate::state::State;
use crate::state::ViewId;
use crate::state::ViewStoreTypes::{self};

pub fn setup(s: &mut State) {
    s.p.mp.doc = s.create_doc(None).unwrap();
    let dse = s.doc_store.get_mut(&s.p.mp.doc).unwrap();
    dse.mode = DocStoreTypes::Mode::Mp;
    dse.max_cursors = Some(1);

    s.p.mp.view = s.create_view(s.p.mp.doc);
    let vse = s.view_store.get_mut(&s.p.mp.view).unwrap();
    vse.cursors.list.clear();
}

pub fn vmode(s: &mut State, view: ViewId) {
    let vse = s.view_store.get_mut(&view).unwrap();
    vse.layout =
        ViewStoreTypes::Layout { hide_gutter: true, mode_line: 0, hide_replacements: true };
}
