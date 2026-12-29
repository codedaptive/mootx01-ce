//! `pbkdf2_sha256`: PBKDF2 with HMAC-SHA256 (RFC 8018 § 5.2).

use super::keyed_hmac_sha256::keyed_hmac_sha256;
use hmac::Mac;

/// PBKDF2-HMAC-SHA256 of `password` under `salt`: `length` bytes from
/// `iterations` rounds. `None` for a count or length of 0, or when the
/// `hmac` crate refuses the password as a key, as Swift's `derive` returns nil.
pub(super) fn pbkdf2_sha256(password: &[u8], salt: &[u8], iterations: u32, length: usize) -> Option<Vec<u8>> {
    if iterations == 0 || length == 0 {
        return None;
    }
    let prf = keyed_hmac_sha256(password)?;
    let mut derived = Vec::with_capacity(length.div_ceil(32) * 32);
    let mut block_index: u32 = 1;
    while derived.len() < length {
        let mut round: [u8; 32] =
            prf.clone().chain_update(salt).chain_update(block_index.to_be_bytes()).finalize().into_bytes().into();
        let mut block = round;
        for _ in 1..iterations {
            round = prf.clone().chain_update(round).finalize().into_bytes().into();
            block.iter_mut().zip(round).for_each(|(sum, byte)| *sum ^= byte);
        }
        derived.extend_from_slice(&block);
        block_index = block_index.wrapping_add(1);
    }
    derived.truncate(length);
    Some(derived)
}

#[cfg(test)] #[path = "pbkdf2_sha256_tests.rs"] mod tests;
