//! Refuses a manifest that SQLite releases read differently.

use crate::{ESTATE_MANIFEST_MAX_DEPTH, ESTATE_MANIFEST_NAME};

/// Refuse, before SQLite reads it, a manifest that SQLite 3.39 and 3.53 were
/// measured to read differently: one with a member name holding an escape
/// sequence (3.39 does not match `$.encryption` against the decoded name, 3.53
/// does), one holding the escape `\u0000` in any string (3.39 stops decoding
/// that string there and reads `"encrypted\u0000"` as encrypted, 3.53 keeps the
/// NUL and reads it as not encrypted), or one nested deeper than
/// `ESTATE_MANIFEST_MAX_DEPTH`. The `\u0000` test is on the escape in the text:
/// the bytes `\\u0000` (an escaped backslash, then the text `u0000`) pass. The
/// scan tracks only strings and brackets, so it runs on bytes that may not be
/// valid JSON; such bytes either pass here and read `false` in SQLite, or are
/// refused here. Refusing is the fail-closed side: the create stops rather
/// than taking an unreadable manifest as "not encrypted".
pub(crate) fn manifest_shape_check(json: &[u8]) -> Result<(), String> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut after_backslash = false;
    let mut string_has_escape = false;
    // True from the close of a string holding an escape until the next byte
    // that is not JSON whitespace; a `:` then makes that string a member name.
    let mut escaped_string_just_closed = false;
    // `index` is needed for the lookahead the `\u0000` test makes: the four
    // bytes after the `u`. `json[index + 1..]` is valid at the last byte too,
    // where it is an empty slice.
    for (index, &byte) in json.iter().enumerate() {
        if in_string {
            if after_backslash {
                after_backslash = false;
                // The `\u0000` escape inside a string: 3.39 stops decoding the
                // string at it and 3.53 keeps the NUL, so the result would depend on
                // the SQLite release linked. Refused whatever the string holds.
                if byte == b'u' && json[index + 1..].starts_with(b"0000") {
                    return Err(format!(
                        "check {ESTATE_MANIFEST_NAME}: a string holds the escape \\u0000"
                    ));
                }
            } else if byte == b'\\' {
                after_backslash = true;
                string_has_escape = true;
            } else if byte == b'"' {
                in_string = false;
                escaped_string_just_closed = string_has_escape;
            }
            continue;
        }
        match byte {
            b' ' | b'\t' | b'\n' | b'\r' => continue,
            b':' if escaped_string_just_closed => {
                return Err(format!(
                    "check {ESTATE_MANIFEST_NAME}: a member name holds an escape sequence"
                ));
            }
            b'"' => {
                in_string = true;
                string_has_escape = false;
            }
            b'{' | b'[' => {
                depth += 1;
                if depth > ESTATE_MANIFEST_MAX_DEPTH {
                    return Err(format!(
                        "check {ESTATE_MANIFEST_NAME}: the JSON nests deeper than \
                         {ESTATE_MANIFEST_MAX_DEPTH} levels"
                    ));
                }
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        escaped_string_just_closed = false;
    }
    Ok(())
}
