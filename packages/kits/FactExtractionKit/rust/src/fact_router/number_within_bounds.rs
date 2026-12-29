use super::{JSON_NUMBER_DIGITS, JSON_NUMBER_EXPONENT, JSON_NUMBER_EXPONENT_CHARACTERS, JSON_NUMBER_LENGTH};

/// Whether the number literal starting at `start` keeps the `JSON_NUMBER_*`
/// bounds, and the index just past it. A literal with no
/// digit where one is due is left to the strict parse, which refuses it.
/// Swift: `FactJSONKeys.numberWithinBounds`.
pub(super) fn number_within_bounds(bytes: &[u8], start: usize) -> (bool, usize) {
    let digit = |i: usize| i < bytes.len() && bytes[i].is_ascii_digit();
    let mut i = start;
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    let integer_start = i;
    while digit(i) {
        i += 1;
    }
    let integer = &bytes[integer_start..i];
    let mut fraction: &[u8] = &[];
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let fraction_start = i;
        while digit(i) {
            i += 1;
        }
        fraction = &bytes[fraction_start..i];
    }
    let mut exponent: i64 = 0;
    let mut exponent_characters: Option<usize> = None;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        let exponent_start = i;
        let mut negative = false;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            negative = bytes[i] == b'-';
            i += 1;
        }
        // Saturating: any exponent past 10^6 is out of bounds whatever its digits.
        while digit(i) {
            exponent = (exponent * 10 + i64::from(bytes[i] - b'0')).min(1_000_000);
            i += 1;
        }
        if negative {
            exponent = -exponent;
        }
        exponent_characters = Some(i - exponent_start);
    }
    if exponent.abs() > JSON_NUMBER_EXPONENT || integer.len() + fraction.len() > JSON_NUMBER_LENGTH {
        return (false, i);
    }
    // With an exponent, Foundation refuses some literals past 17 digit characters, and any exponent written in
    // more than 4 characters with its sign (`1e+0300`), that serde_json reads.
    if let Some(characters) = exponent_characters {
        if characters > JSON_NUMBER_EXPONENT_CHARACTERS || integer.len() + fraction.len() > JSON_NUMBER_DIGITS {
            return (false, i);
        }
    }
    let significant_integer: &[u8] = match integer.iter().position(|b| *b != b'0') {
        Some(first) => &integer[first..],
        None => &[],
    };
    let (effective, significant) = if !significant_integer.is_empty() {
        (significant_integer.len() as i64 - 1 + exponent, significant_integer.len() + fraction.len())
    } else if let Some(first) = fraction.iter().position(|b| *b != b'0') {
        (exponent - (first as i64 + 1), fraction.len() - first)
    } else {
        // Zero. Written with an exponent (`0e1`, `0.00e5`), Swift's `JSONDecoder` refuses some forms that
        // serde_json reads as 0, so both ports refuse zero with an exponent.
        return (exponent_characters.is_none(), i);
    };
    (significant <= JSON_NUMBER_DIGITS && effective.abs() <= JSON_NUMBER_EXPONENT, i)
}
