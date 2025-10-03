use strum::ParseError;
pub const DOT: &str = "•";

/// Marker to use when plotting data points
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Marker {
    /// One point per cell in shape of dot (`•`)
    #[default]
    Dot,
    /// One point per cell in shape of a block (`█`)
    Block,
    /// One point per cell in the shape of a bar (`▄`)
    Bar,
    /// Use the [Unicode Braille Patterns](https://en.wikipedia.org/wiki/Braille_Patterns) block to
    /// represent data points.
    ///
    /// This is a 2x4 grid of dots, where each dot can be either on or off.
    ///
    /// Note: Support for this marker is limited to terminals and fonts that support Unicode
    /// Braille Patterns. If your terminal does not support this, you will see unicode replacement
    /// characters (`�`) instead of Braille dots (`⠓`, `⣇`, `⣿`).
    Braille,
    /// Use the unicode block and half block characters (`█`, `▄`, and `▀`) to represent points in
    /// a grid that is double the resolution of the terminal. Because each terminal cell is
    /// generally about twice as tall as it is wide, this allows for a square grid of pixels.
    HalfBlock,
    Character(char)
}

/// Implementation of FromStr for the Marker
/// 
/// FromStr macros do not support data carrying enums and need to be implemented to account for varying enum types
impl core::str::FromStr for Marker {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Dot" => Ok(Marker::Dot),
            "Block" => Ok(Marker::Block),
            "Bar" => Ok(Marker::Bar),
            "Braille" => Ok(Marker::Braille),
            "HalfBlock" => Ok(Marker::HalfBlock),
            _ if s.starts_with("Character(") && s.ends_with(")") => {
                let inner = &s["Character(".len()..s.len() - 1];
                if inner.chars().count() == 1 {
                    Ok(Marker::Character(inner.chars().next().unwrap()))
                } else {
                    Err(ParseError::VariantNotFound)
                }
            }
            _ => Err(ParseError::VariantNotFound),
        }
    }
}

/// Implementation of Display for the Marker
/// 
/// FromStr macros do not support data carrying enums and need to be implemented to account for varying enum types
impl core::fmt::Display for Marker {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Marker::Dot => write!(f, "Dot"),
            Marker::Block => write!(f, "Block"),
            Marker::Bar => write!(f, "Bar"),
            Marker::Braille => write!(f, "Braille"),
            Marker::HalfBlock => write!(f, "HalfBlock"),
            Marker::Character(c) => write!(f, "Character({})", c), // include the char
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use strum::ParseError;

    use super::*;

    #[test]
    fn marker_tostring() {
        assert_eq!(Marker::Dot.to_string(), "Dot");
        assert_eq!(Marker::Block.to_string(), "Block");
        assert_eq!(Marker::Bar.to_string(), "Bar");
        assert_eq!(Marker::Braille.to_string(), "Braille");
        assert_eq!(Marker::Character('x').to_string(), "Character(x)");
    }

    #[test]
    fn marker_from_str() {
        assert_eq!("Dot".parse::<Marker>(), Ok(Marker::Dot));
        assert_eq!("Block".parse::<Marker>(), Ok(Marker::Block));
        assert_eq!("Bar".parse::<Marker>(), Ok(Marker::Bar));
        assert_eq!("Braille".parse::<Marker>(), Ok(Marker::Braille));
        assert_eq!("Character(x)".parse::<Marker>(), Ok(Marker::Character('x')));
        assert_eq!("".parse::<Marker>(), Err(ParseError::VariantNotFound));
    }
}
