// pbkdf2.rs — RFC 8018 §5.2 PBKDF2-HMAC-SHA256 over the in-repo HMAC.
//
// Every HMAC call is hkdf::hmac, which is built only on the in-repo
// sha256::hash, so a derived key is byte-identical on every target and matches
// the Swift port.
//
// The construction, with hLen = 32:
//
//   DK  = T_1 || T_2 || ... || T_l, truncated to dkLen bytes
//   T_i = U_1 ^ U_2 ^ ... ^ U_c
//   U_1 = HMAC-SHA256(key=P, data=S || INT_32_BE(i))
//   U_j = HMAC-SHA256(key=P, data=U_{j-1})
//
// where l = ceil(dkLen / 32), c is the iteration count, and i counts from 1.

use crate::hkdf::hmac;
use crate::sha256::secure_zero;

/// RFC 8018 §5.2 step 1: dkLen may be at most (2^32 - 1) × hLen bytes.
const MAX_OUTPUT_BYTE_COUNT: u64 = 0xFFFF_FFFF * 32;

/// RFC 8018 PBKDF2-HMAC-SHA256.
///
/// Derives `output_byte_count` bytes from `password` and `salt` with
/// `iterations` HMAC rounds per 32-byte block.
///
/// Returns `None`, before allocating anything, when `iterations` is 0, when
/// `output_byte_count` is 0, or when `output_byte_count` exceeds
/// (2^32 - 1) × 32 = 137 438 953 440 bytes (RFC 8018 §5.2 step 1, "derived key
/// too long"). The package raises no errors on its public surface, so these
/// cases are `None`, never a panic.
///
/// Wiping: every U, every T and the `S || INT_32_BE(i)` block input are wiped
/// once no longer needed, and the bytes of the final block past
/// `output_byte_count` are wiped before truncation. The returned key, `password`
/// and `salt` are caller-owned and not wiped; the caller wipes the key when done.
/// The wipe covers the named bindings only. Each U is returned by `hmac` as a
/// `[u8; 32]` by value, so compiler-generated moves and return-slot copies of it
/// can remain in dead stack frames; those copies are not wiped.
pub fn derive_key(
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_byte_count: usize,
) -> Option<Vec<u8>> {
    // Compared in u64 so a 32-bit usize never truncates the limit.
    if iterations == 0
        || output_byte_count == 0
        || output_byte_count as u64 > MAX_OUTPUT_BYTE_COUNT
    {
        return None;
    }
    // Whole 32-byte blocks, allocated once: each T_i is copied straight into its
    // block, so no reallocation frees an unwiped buffer.
    let mut derived = vec![0u8; output_byte_count.div_ceil(32) * 32];
    // S || INT_32_BE(i), sized exactly; only the four index bytes change per block.
    let mut block_input = Vec::with_capacity(salt.len() + 4);
    block_input.extend_from_slice(salt);
    block_input.extend_from_slice(&[0u8; 4]);
    // The limit above caps the block count at 2^32 - 1, so `as u32` cannot
    // truncate, and block_indices ends at that count without stepping past it.
    let block_count = (derived.len() / 32) as u32;
    for (block, index) in derived.chunks_exact_mut(32).zip(block_indices(block_count)) {
        block_input[salt.len()..].copy_from_slice(&index.to_be_bytes());
        let mut u = hmac(password, &block_input);
        let mut t = u;
        for _ in 1..iterations {
            // Assigning over `u` overwrites U_{j-1} in place with U_j.
            u = hmac(password, &u);
            t.iter_mut().zip(u.iter()).for_each(|(t_byte, u_byte)| *t_byte ^= u_byte);
        }
        block.copy_from_slice(&t);
        secure_zero(&mut u);
        secure_zero(&mut t);
    }
    secure_zero(&mut block_input);
    // `truncate` only lowers the length and leaves the tail bytes in the
    // allocation, so the tail of the final block is wiped first.
    secure_zero(&mut derived[output_byte_count..]);
    derived.truncate(output_byte_count);
    Some(derived)
}

/// The block indices i = 1, 2, ..., `block_count` that INT_32_BE(i) encodes.
///
/// A `RangeInclusive` marks itself exhausted at its last value instead of
/// computing `end + 1`, so `block_count == u32::MAX` ends without overflow.
fn block_indices(block_count: u32) -> impl Iterator<Item = u32> {
    1..=block_count
}

#[cfg(test)]
#[path = "pbkdf2_tests.rs"]
mod tests;
