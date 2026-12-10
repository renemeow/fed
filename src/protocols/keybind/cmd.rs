use crate::types::render::WindowId;

#[derive(Clone, Copy)]
pub enum KeybindCmd {
    Show { window: WindowId },
}
