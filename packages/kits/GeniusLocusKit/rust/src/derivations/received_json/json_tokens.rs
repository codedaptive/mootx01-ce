//! JSON token scanners: strings with their escapes, keys and integer literals.

use super::CONFUSABLE_KEY_SCALARS;

/// One JSON string, from its opening quote: where it ends and what it holds
/// after unescaping.
pub(super) struct ScannedString {
    /// The index of the closing quote, or the byte count when the string is
    /// not closed (serde_json refuses that).
    pub(super) end: usize,
    pub(super) is_ascii: bool,
    pub(super) has_confusable: bool,
}

/// Whether the token at `start` is an i64 integer literal: an optional minus
/// and `0` or a digit 1 to 9 followed by digits, with no fraction, no
/// exponent, no leading zero and no `-0`, between -9223372036854775808 and
/// 9223372036854775807. The range is checked here, not left to the decoder:
/// this port reads fact integers from a `serde_json::Value`, which takes an
/// out-of-range or `-0` literal as no integer (`as_i64` is `None`) instead of
/// refusing it. A 19-digit bitmap inside the range passes.
pub(super) fn is_integer_literal(bytes: &[u8], start: usize) -> bool {
    let negative = bytes[start] == b'-';
    let digits = start + usize::from(negative);
    let mut index = digits;
    while index < bytes.len() && bytes[index].is_ascii_digit() { index += 1; }
    // The literal ends at a delimiter; `.`, `e`, `E` or any other byte here
    // means it is not an integer.
    if index == digits || !(index == bytes.len() || matches!(bytes[index], b' ' | b'\t' | b'\n' | b'\r' | b',' | b'}' | b']')) {
        return false;
    }
    let literal = &bytes[digits..index];
    if literal[0] == b'0' { return literal.len() == 1 && !negative; }
    // Equal-length digit strings compare as numbers.
    let limit: &[u8] = if negative { b"9223372036854775808" } else { b"9223372036854775807" };
    literal.len() < limit.len() || (literal.len() == limit.len() && literal <= limit)
}

/// Scans the string whose opening quote is at `start` (rule 1): `None` when it
/// holds a bad escape. Records whether its text after unescaping is ASCII and
/// whether it holds a confusable char (rule 2).
pub(super) fn scan_string(bytes: &[u8], start: usize) -> Option<ScannedString> {
    let mut scanned = ScannedString { end: bytes.len(), is_ascii: true, has_confusable: false };
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => { scanned.end = index; return Some(scanned); }
            b'\\' => {
                // An escape at the very end leaves the string unclosed;
                // serde_json refuses it.
                let Some(&letter) = bytes.get(index + 1) else { return Some(scanned) };
                match letter {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => index += 2,
                    b'u' => {
                        let unit = hex4(bytes, index + 2)?;
                        match unit {
                            0xD800..=0xDBFF => {
                                // A high surrogate must be followed by a low one.
                                if bytes.get(index + 6) != Some(&b'\\') || bytes.get(index + 7) != Some(&b'u')
                                    || !(0xDC00..=0xDFFF).contains(&hex4(bytes, index + 8)?) { return None; }
                                scanned.is_ascii = false;
                                index += 12;
                            }
                            0xDC00..=0xDFFF => return None,
                            _ => {
                                if unit > 0x7F { scanned.is_ascii = false; }
                                if CONFUSABLE_KEY_SCALARS.iter().any(|&c| c as u32 == unit) { scanned.has_confusable = true; }
                                index += 6;
                            }
                        }
                    }
                    _ => return None,
                }
            }
            byte => {
                if byte > 0x7F {
                    scanned.is_ascii = false;
                    let mut buffer = [0u8; 4];
                    if CONFUSABLE_KEY_SCALARS.iter().any(|c| bytes[index..].starts_with(c.encode_utf8(&mut buffer).as_bytes())) {
                        scanned.has_confusable = true;
                    }
                }
                index += 1;
            }
        }
    }
    Some(scanned)
}

/// The four hex digits at `index` as a UTF-16 code unit, or `None`.
pub(super) fn hex4(bytes: &[u8], index: usize) -> Option<u32> {
    let digits = bytes.get(index..index + 4)?;
    digits.iter().try_fold(0u32, |unit, &byte| Some(unit << 4 | (byte as char).to_digit(16)?))
}

/// A key's text, quotes included, unescaped. A key with no backslash is its
/// bytes; one with an escape goes through serde_json's string decoder, as in
/// `json_has_duplicate_keys`, so an escaped spelling such as
/// `"canonical\u0056alues"` is `canonicalValues` for the position match
/// too.
pub(super) fn decoded_key(quoted: &[u8]) -> Option<String> {
    if !quoted.contains(&b'\\') { return std::str::from_utf8(&quoted[1..quoted.len() - 1]).ok().map(str::to_owned); }
    serde_json::from_slice::<String>(quoted).ok()
}
