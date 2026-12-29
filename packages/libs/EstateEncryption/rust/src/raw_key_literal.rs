//! The SQL literal a raw key is spliced into.

use crate::{INSTALL_KEY_BYTE_COUNT, MigrationResult, sqlite_error};

/// The one place a key's hex is spliced into SQL: the `x'<hex>'` literal that a
/// keying PRAGMA or ATTACH carries, wrapped in double quotes. `open_raw` and
/// `export_encrypted_copy` both build their statements from this, so the rule
/// that only hex digits reach SQL holds by construction, not by each caller.
/// Both then require an active cipher on the keyed schema before any further
/// statement: successful keying can leave no codec (SQLCipher's failed first initialization).
///
/// Accepted: exactly `INSTALL_KEY_BYTE_COUNT * 2` bytes, every one an ASCII hex
/// digit, in either case; the digits are carried unchanged. The check runs over
/// bytes, not characters: the length is a byte count, and a fullwidth digit, a
/// combining mark or any other multibyte character has a non-ASCII byte, so it
/// is refused. A quote, space or NUL would end the `x'...'` literal early, so
/// none can pass. SQLCipher reads an `x'...'` of any other length as a
/// passphrase, not a raw key, which is why the length is checked here.
///
/// Refused: every other input, including the empty string. Empty is refused, not
/// read as "no key": no caller maps it to an unkeyed open. The refusal is the
/// `keying` error, with fixed text identical to the Swift port, and it never
/// carries the input.
pub(crate) fn raw_key_literal(key_hex: &str) -> MigrationResult<String> {
    if key_hex.len() == INSTALL_KEY_BYTE_COUNT * 2
        && key_hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Ok(format!("\"x'{key_hex}'\""));
    }
    Err(sqlite_error("keying", "the key is not a 32-byte raw key"))
}
