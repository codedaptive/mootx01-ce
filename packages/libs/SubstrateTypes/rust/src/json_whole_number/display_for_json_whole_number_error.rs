use std::fmt;

use super::JsonWholeNumberError;

impl fmt::Display for JsonWholeNumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "text is not a JSON number",
            Self::ExponentTooLarge => "JSON number exponent magnitude exceeds 127",
            Self::Fraction => "JSON number is not whole",
            Self::OutOfRange => "JSON number is outside the allowed range",
        })
    }
}
