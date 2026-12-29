// hkdf/extract.rs: RFC 5869 §2.2 Extract step.

use super::hmac;

/// RFC 5869 §2.2 Extract step.
/// `prk = HMAC-SHA256(key=salt, data=ikm)`
///
/// The returned PRK is caller-owned; the caller wipes it after use.
///
/// This function has no named locals of its own to wipe. The `[u8; 32]` PRK is
/// returned by value, so compiler-generated moves and return-slot copies of it can
/// remain in dead stack frames; those copies are not wiped (see `hmac`).
pub(crate) fn extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    hmac(salt, ikm)
}
