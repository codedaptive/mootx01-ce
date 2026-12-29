/// The most characters, sign included, the exponent of a number literal both
/// ports read alike may be written in: Foundation refuses `1e+0300`, which
/// serde_json reads. A literal with an exponent also carries at most
/// `JSON_NUMBER_DIGITS` digit characters, past which Foundation refuses some
/// that serde_json reads, and is never a zero (`0e1`), some forms of which
/// Swift's `JSONDecoder` refuses. Swift: `FactJSONKeys.numberBounds.exponentCharacters`.
pub const JSON_NUMBER_EXPONENT_CHARACTERS: usize = 4;
