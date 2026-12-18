use serde::Deserialize;
use termion::color;

/// A terminal foreground color configured by name.
///
/// In KDL the variant names are kebab-case (e.g. `light-black`).
/// In legacy TOML configs they are snake_case (e.g. `light_black`).
#[derive(knus::DecodeScalar, Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    LightBlack,
    LightRed,
    LightGreen,
    LightYellow,
    LightBlue,
    LightMagenta,
    LightCyan,
    LightWhite,
}

impl Color {
    /// Returns the ANSI escape sequence for this color as a foreground color.
    pub fn fg_str(&self) -> &'static str {
        match self {
            Color::Black => color::Black.fg_str(),
            Color::Red => color::Red.fg_str(),
            Color::Green => color::Green.fg_str(),
            Color::Yellow => color::Yellow.fg_str(),
            Color::Blue => color::Blue.fg_str(),
            Color::Magenta => color::Magenta.fg_str(),
            Color::Cyan => color::Cyan.fg_str(),
            Color::White => color::White.fg_str(),
            Color::LightBlack => color::LightBlack.fg_str(),
            Color::LightRed => color::LightRed.fg_str(),
            Color::LightGreen => color::LightGreen.fg_str(),
            Color::LightYellow => color::LightYellow.fg_str(),
            Color::LightBlue => color::LightBlue.fg_str(),
            Color::LightMagenta => color::LightMagenta.fg_str(),
            Color::LightCyan => color::LightCyan.fg_str(),
            Color::LightWhite => color::LightWhite.fg_str(),
        }
    }
}
