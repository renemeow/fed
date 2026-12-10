use std::str::FromStr;

use crossterm::style::Color;
use serde::Deserialize;

#[derive(Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }
}

impl From<Rgb> for Color {
    fn from(val: Rgb) -> Self { Self::Rgb { r: val.r, g: val.g, b: val.b } }
}

impl FromStr for Rgb {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if let Some(hex) = value.strip_prefix('#')
            && hex.len() == 6
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            let channel = |off| u8::from_str_radix(&hex[off..off + 2], 16).unwrap();
            return Ok(Self::new(channel(0), channel(2), channel(4)));
        }

        Err("Expected the #RRGGBB format")
    }
}

impl TryFrom<String> for Rgb {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> { Self::from_str(value.as_str()) }
}
