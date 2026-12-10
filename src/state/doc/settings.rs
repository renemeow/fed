use crate::state::DocStoreTypes::Indentation;

#[derive(Clone, Copy, Default)]
pub struct DocSettings {
    pub indentation: Indentation,
}
