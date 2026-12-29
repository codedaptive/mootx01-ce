//! `raw_key_hex_literal`: the key form check every SQL site applies to the whole-file key, and its refusal.

use crate::{StorageError, StorageResult};

/// The raw key length SQLCipher takes as a cipher key: 256 bits.
pub(crate) const RAW_KEY_BYTE_COUNT: usize = 32;

/// The refusal text for a whole-file key in the wrong form. Fixed, so it can
/// never carry the key.
pub(crate) const RAW_KEY_REFUSAL: &str =
    "the whole-file key is not a 32-byte raw key (64 ASCII hex characters)";

/// The one check every SQL site applies before it writes the whole-file key
/// into a statement (PERSISTENCEKIT_SPEC B-12, "The key form"): the literal
/// `"x'<hex>'"` for `PRAGMA key = <literal>` or `ATTACH ... KEY <literal>`.
///
/// SQLCipher reads `"x'<hex>'"` as a raw key only when the hex is exactly 64
/// characters. Any other text inside the quotes is taken as a passphrase and
/// run through the KDF, so a malformed key does not fail: it keys the file
/// with a different, derived key. A BOUND key parameter also takes the
/// passphrase path, so the key is interpolated, and this check is what keeps
/// it to hex.
///
/// `None` or an empty string is no key: `Ok(None)`, and the caller issues no
/// `PRAGMA key` and attaches with `KEY ''` (plaintext). Anything but exactly
/// 64 ASCII hex bytes, either case, is `InvalidConfiguration` with
/// `RAW_KEY_REFUSAL`. The length and the alphabet are checked on the bytes:
/// a Unicode digit class would accept fullwidth digits.
pub(crate) fn raw_key_hex_literal(key_hex: Option<&str>) -> StorageResult<Option<String>> {
    match key_hex {
        None | Some("") => Ok(None),
        Some(hex) if hex.len() == RAW_KEY_BYTE_COUNT * 2 && hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Ok(Some(format!("\"x'{hex}'\"")))
        }
        Some(_) => Err(raw_key_refused()),
    }
}

/// The `PRAGMA key` / `ATTACH ... KEY` literal for raw key bytes, through
/// `raw_key_hex_literal`: a key that is not 32 bytes is refused, and a
/// zero-byte key is refused rather than read as no key.
pub(super) fn raw_key_literal(key: &[u8]) -> StorageResult<String> {
    match raw_key_hex_literal(Some(&estate_encryption::key_hex(key)))? {
        Some(literal) => Ok(literal),
        // A zero-byte key hex-encodes to "", which the check reads as no key.
        None => Err(raw_key_refused()),
    }
}

/// The `InvalidConfiguration` every key-form refusal returns.
pub(super) fn raw_key_refused() -> StorageError {
    StorageError::InvalidConfiguration { reason: RAW_KEY_REFUSAL.to_string() }
}
