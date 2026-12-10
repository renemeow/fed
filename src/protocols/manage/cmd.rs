use crate::types::render::WindowId;

#[derive(Clone, Copy)]
#[allow(unused)]
pub enum ManageCmd {
    Show { window: WindowId },

    Select,
    Close,
}
