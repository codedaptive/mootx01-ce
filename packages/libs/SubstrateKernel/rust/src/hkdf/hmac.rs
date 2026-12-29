// hkdf/hmac.rs: RFC 2104 HMAC-SHA256 over the in-repo sha256::hash.

use crate::sha256;

/// RFC 2104 HMAC-SHA256.
///
/// HMAC(key, data) = SHA256((key ^ opad) || SHA256((key ^ ipad) || data))
/// where ipad = 0x36 × 64, opad = 0x5C × 64. Keys longer than the block size
/// (64 bytes) are pre-hashed per RFC 2104 §2.
///
/// Public so substrate-lib's KeyedCommitment API can compute HMAC-SHA256
/// over canonical leaf payload bytes without reimplementing the
/// construction.
///
/// Wiping: the normalised key block, the hashed long key, both pads, the inner
/// input, the outer input and the inner digest are wiped before return. `key` and
/// `data` are borrowed and not wiped. The returned MAC is caller-owned.
///
/// The wipe covers the named bindings only. The fixed-size arrays `k`, `ipad` and
/// `opad`, and the `[u8; 32]` values (the hashed long key, the inner digest and the
/// MAC), may be copied, moved or returned by value by the compiler. Those copies can
/// remain in dead stack frames and are not wiped.
pub fn hmac(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    // Normalise the key to exactly BLOCK_SIZE bytes. A long key is replaced by
    // its hash. That hash is a secret derived from the key, so it is wiped once
    // copied into the block.
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let mut hashed = sha256::hash(key);
        k[..32].copy_from_slice(&hashed);
        sha256::secure_zero(&mut hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    // ipad = 0x36 × BLOCK_SIZE, opad = 0x5C × BLOCK_SIZE. The key block is not
    // needed once both pads are derived, so it is wiped here.
    let mut ipad: [u8; BLOCK_SIZE] = core::array::from_fn(|i| k[i] ^ 0x36);
    let mut opad: [u8; BLOCK_SIZE] = core::array::from_fn(|i| k[i] ^ 0x5c);
    sha256::secure_zero(&mut k);

    // inner = SHA256(ipad || data), built in one exactly-sized buffer.
    let mut inner_input = Vec::with_capacity(BLOCK_SIZE + data.len());
    inner_input.extend_from_slice(&ipad);
    inner_input.extend_from_slice(data);
    let mut inner = sha256::hash(&inner_input);
    sha256::secure_zero(&mut inner_input);
    sha256::secure_zero(&mut ipad);

    // outer = SHA256(opad || inner)
    let mut outer_input = Vec::with_capacity(BLOCK_SIZE + 32);
    outer_input.extend_from_slice(&opad);
    outer_input.extend_from_slice(&inner);
    let mac = sha256::hash(&outer_input);
    sha256::secure_zero(&mut outer_input);
    sha256::secure_zero(&mut opad);
    sha256::secure_zero(&mut inner);
    mac
}
