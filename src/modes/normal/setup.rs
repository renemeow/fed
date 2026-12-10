use crate::state::State;
use crate::state::ViewId;

pub fn vmode(s: &mut State, view: ViewId) {
    let vse = s.view_store.get_mut(&view).unwrap();
    let doc = s.index.view_to_doc(view).unwrap();

    vse.settings.clone_from(s.view_settings.ext(s.doc_store[&doc].doc.path.as_deref()));
}
