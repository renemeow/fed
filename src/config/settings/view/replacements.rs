use serde::Deserialize;
use serde::Deserializer;
use serde::de;
use unicode_width::UnicodeWidthChar;

use crate::state::ViewStoreTypes::Replacements;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReplacementsPatch {
    space: Option<Glyph>,
    tab: Option<[Glyph; 2]>,
    newline: Option<Glyph>,
    carriage_return: Option<Glyph>,
}

impl ReplacementsPatch {
    pub(super) const fn apply(self, base: &mut Replacements) {
        if let Some(Glyph(space)) = self.space {
            base.space = Some(space);
        }
        if let Some([Glyph(start), Glyph(fill)]) = self.tab {
            base.tab = Some((start, fill));
        }
        if let Some(Glyph(newline)) = self.newline {
            base.newline = Some(newline);
        }
        if let Some(Glyph(carriage_return)) = self.carriage_return {
            base.carriage_return = Some(carriage_return);
        }
    }
}

// Temporary helper struct for deserialization.
struct Glyph(char);

impl<'de> Deserialize<'de> for Glyph {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let glyph = String::deserialize(deserializer)?;

        let mut chars = glyph.chars();
        match (chars.next(), chars.next()) {
            (Some(ch), None) if !ch.is_control() && ch.width() == Some(1) => Ok(Self(ch)),
            _ => Err(de::Error::custom("expected a single one-width character")),
        }
    }
}
