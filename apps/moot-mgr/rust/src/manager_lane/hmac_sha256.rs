//! HMAC-SHA256 (RFC 2104) for the manager lane's SCRAM keys, proofs and signatures.

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

use super::scram_constants::KEY_BYTE_COUNT;

/// SHA-256's block size: RFC 2104 hashes a longer key and zero-pads a shorter one to it.
const BLOCK_BYTE_COUNT: usize = 64;

/// HMAC-SHA256 of `message` under `key`. The key is brought to block size here so the
/// fixed-size constructor can be used: the slice constructor returns a `Result` whose
/// error HMAC never produces.
pub(crate) fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; KEY_BYTE_COUNT] {
    let mut block = [0u8; BLOCK_BYTE_COUNT];
    if key.len() > BLOCK_BYTE_COUNT {
        block[..KEY_BYTE_COUNT].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut mac = <Hmac<Sha256> as KeyInit>::new(&block.into());
    mac.update(message);
    mac.finalize().into_bytes().into()
}
