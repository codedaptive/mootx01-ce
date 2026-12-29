// config_json/is_well_formed.rs — the well-formedness half of the readability rule.

use super::{MAXIMUM_NESTING, NUMBER_DIGITS, NUMBER_EXPONENT, NUMBER_EXPONENT_CHARACTERS, NUMBER_LENGTH};
use serde_json::Value;

/// Whether the number literal starting at `start` keeps the `NUMBER_*` bounds,
/// and the index just past it. A literal with no digit where one is due is left
/// to the strict parse, which refuses it. Swift twin: `ConfigJSONText.numberWithinBounds`.
fn number_within_bounds(bytes: &[u8], start: usize) -> (bool, usize) {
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
    if exponent.abs() > NUMBER_EXPONENT || integer.len() + fraction.len() > NUMBER_LENGTH {
        return (false, i);
    }
    // With an exponent, Foundation refuses some literals past 17 digit characters,
    // and any exponent written in more than 4 characters with its sign (`1e+0300`),
    // that serde_json reads.
    if let Some(characters) = exponent_characters {
        if characters > NUMBER_EXPONENT_CHARACTERS || integer.len() + fraction.len() > NUMBER_DIGITS {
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
        // Zero. A zero written with an exponent (`0e1`, `0.00e5`) is refused: Swift's
        // `JSONDecoder` refuses some of those forms, which serde_json reads as 0, so the
        // two ports must refuse them all.
        return (exponent_characters.is_none(), i);
    };
    (significant <= NUMBER_DIGITS && effective.abs() <= NUMBER_EXPONENT, i)
}

/// Whether `bytes` is text both ports' parsers read alike: valid UTF-8 with no
/// byte-order mark and no control byte but tab, line feed and carriage return, no
/// comma before a closing `}` or `]`, and containers nested at most
/// `MAXIMUM_NESTING` deep. Strings are skipped for the comma and nesting rules, so
/// their contents never count there. serde_json already refuses all but the
/// nesting limit. Foundation reads UTF-16 (whose NUL bytes are valid UTF-8), a
/// byte-order mark and a trailing comma, so the Swift twin (`ConfigJSONText.wellFormed`)
/// is what makes the ports agree. Every number literal must keep the `NUMBER_*`
/// bounds (`number_within_bounds`: 17 significant digits, 24 digit characters, 17
/// with an exponent, an exponent of at most 4 characters, never a zero with an
/// exponent, exponents within ±300), because past them the two parsers give
/// different verdicts. Foundation reads `-1e400` as -infinity and refuses 167-digit
/// integers, `1e-1000`, long leading-zero fractions and some long literals with an
/// exponent that serde_json reads. The whole text must also parse as a serde_json
/// `Value`, because the Swift twin checks it with `JSONSerialization`, whose accept
/// or refuse verdict inside the bounds matches.
pub(crate) fn is_well_formed(bytes: &[u8]) -> bool {
    if std::str::from_utf8(bytes).is_err()
        || bytes.starts_with(&[0xEF, 0xBB, 0xBF])
        || bytes.iter().any(|b| *b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r'))
    {
        return false;
    }
    let (mut depth, mut after_comma, mut index) = (0usize, false, 0usize);
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                index += 1;
                while index < bytes.len() && bytes[index] != b'"' {
                    index += if bytes[index] == b'\\' { 2 } else { 1 };
                }
                after_comma = false;
            }
            b'{' | b'[' => {
                depth += 1;
                if depth > MAXIMUM_NESTING {
                    return false;
                }
                after_comma = false;
            }
            b'}' | b']' => {
                if after_comma {
                    return false;
                }
                depth = depth.saturating_sub(1);
            }
            b',' => after_comma = true,
            b' ' | b'\t' | b'\n' | b'\r' => {}
            b'-' | b'0'..=b'9' => {
                let (within, end) = number_within_bounds(bytes, index);
                if !within {
                    return false;
                }
                // `end` is the index just past the literal; stepping to `end - 1` lets the
                // loop's increment land on it.
                index = index.max(end.saturating_sub(1));
                after_comma = false;
            }
            _ => after_comma = false,
        }
        index += 1;
    }
    serde_json::from_slice::<Value>(bytes).is_ok()
}
