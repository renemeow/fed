use crate::state::DocStoreTypes;
use crate::state::State;
use crate::state::ViewId;
use crate::state::ViewStoreTypes::{self};

pub fn setup(s: &mut State) {
    s.p.picker.input_doc = s.create_doc(None).unwrap();
    let input_dse = s.doc_store.get_mut(&s.p.picker.input_doc).unwrap();
    input_dse.mode = DocStoreTypes::Mode::Picker;
    input_dse.max_cursors = Some(1);

    s.p.picker.list_doc = s.create_doc(None).unwrap();
    let list_dse = s.doc_store.get_mut(&s.p.picker.list_doc).unwrap();
    list_dse.mode = DocStoreTypes::Mode::Picker;
    list_dse.read_only = true;
    list_dse.max_cursors = Some(1);

    s.p.picker.input_view = s.create_view(s.p.picker.input_doc);
    s.p.picker.list_view = s.create_view(s.p.picker.list_doc);
}

pub fn vmode(s: &mut State, view: ViewId) {
    let vse = s.view_store.get_mut(&view).unwrap();
    vse.layout =
        ViewStoreTypes::Layout { hide_gutter: true, mode_line: 0, hide_replacements: true };
}
