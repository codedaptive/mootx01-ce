// id_spellings_from_text.rs
//
// Lookup spellings for an id held as text, in exact, uppercase, lowercase
// priority, without repeats. Swift's `RowKeyDerivation.idSpellings(fromText:)`
// is the twin, and its test `idSpellingsFromTextVectors` the twin of the tests here.

use super::parse_uuid_text;

/// The spellings a lookup asks for when an id is held as text: the text as
/// given, then, for UUID text ([`parse_uuid_text`]), its uppercase and its
/// lowercase hyphenated forms, without repeats. Swift writes UUID text in
/// uppercase and Rust in lowercase, so a lookup asks for both.
pub fn id_spellings_from_text(text: &str) -> Vec<String> {
    let mut spellings = vec![text.to_string()];
    let Some(id) = parse_uuid_text(text) else {
        return spellings;
    };
    for spelling in [id.to_string().to_uppercase(), id.to_string()] {
        if !spellings.contains(&spelling) {
            spellings.push(spelling);
        }
    }
    spellings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_spellings_from_text_vectors() {
        const LOWER: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
        const UPPER: &str = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";
        const MIXED: &str = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
        const SIMPLE: &str = "0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d";
        const NUL: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\0";
        const NUL_JUNK: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\0junk";
        const DIGITS: &str = "00000000-0000-4000-8000-000000000001";

        for (input, expected) in [
            (LOWER, vec![LOWER, UPPER]),
            (UPPER, vec![UPPER, LOWER]),
            (MIXED, vec![MIXED, UPPER, LOWER]),
            ("Room-A", vec!["Room-A"]),
            (SIMPLE, vec![SIMPLE]),
            (NUL, vec![NUL]),
            (NUL_JUNK, vec![NUL_JUNK]),
            (DIGITS, vec![DIGITS]),
        ] {
            assert_eq!(id_spellings_from_text(input), expected, "input: {input:?}");
        }
    }
}
