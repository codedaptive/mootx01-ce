// hkdf.rs — RFC 5869 HKDF-SHA256 over the in-repo sha256 primitive.
//
// Both legs use ONLY the in-repo sha256::hash for inner and outer hashes, so a
// scope key is byte-identical on every target. The grant-crypto conformance gate
// depends on that identity.
//
// The two-step RFC 5869 construction:
//
//   extract(salt, ikm) → prk
//     HMAC-SHA256(key=salt, data=ikm)
//
//   expand(prk, info, length) → okm
//     T(1) = HMAC-SHA256(key=prk, data=info || 0x01)
//     T(n) = HMAC-SHA256(key=prk, data=T(n-1) || info || n)
//     okm  = T(1) || T(2) || ... truncated to `length` bytes
//
// HMAC-SHA256 is the RFC 2104 construction:
//   HMAC(key, data) = SHA256((key xor opad) || SHA256((key xor ipad) || data))
//   where ipad = 0x36 × 64, opad = 0x5C × 64.
//   Keys longer than 64 bytes are SHA-256-hashed first (RFC 2104 §2).

mod derive_key;
mod derive_key_with_byte_salt;
mod expand;
mod extract;
mod hmac;
pub use derive_key::derive_key;
pub use derive_key_with_byte_salt::derive_key_with_byte_salt;
pub(crate) use expand::expand;
pub(crate) use extract::extract;
pub use hmac::hmac;

#[cfg(test)]
mod tests;
