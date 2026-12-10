use serde::Deserialize;
use serde::Deserializer;
use serde::de;

use crate::util::newtype;

newtype!(TabWidth, usize, Clone, Copy, PartialEq, Eq, Hash);

impl Default for TabWidth {
    fn default() -> Self { Self(4) }
}

impl<'de> Deserialize<'de> for TabWidth {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let width = usize::deserialize(deserializer)?;
        if width == 0 {
            return Err(de::Error::custom("tab_width must be greater than zero"));
        }

        Ok(Self(width))
    }
}
