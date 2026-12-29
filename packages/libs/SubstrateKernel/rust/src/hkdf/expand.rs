// hkdf/expand.rs: RFC 5869 §2.3 Expand step.

use crate::sha256;

use super::hmac;

/// RFC 5869 §2.3 Expand step.
///
/// Generates `length` bytes of key material by chaining HMAC invocations,
/// each appending the 1-byte counter. `length` must be ≤ 32 × 255 = 8160.
///
/// `prk` is borrowed, so this function does not wipe it; the caller that owns
/// the PRK wipes it. The returned `Vec` is caller-owned.
///
/// Wiping: the named locals `data`, `t` (T(n-1), then T(n)) and `t_n` are wiped,
/// and the tail of `okm` past `length` is wiped before truncation. Each T(n) is
/// returned by `hmac` as a `[u8; 32]` by value, so compiler-generated moves and
/// return-slot copies of it can remain in dead stack frames and are not wiped.
/// The wipe covers the named bindings only.
pub(crate) fn expand(prk: &[u8; 32], info: &[u8], length: usize) -> Vec<u8> {
    assert!(
        length <= 32 * 255,
        "HKDF-SHA256 can produce at most 8160 bytes"
    );
    // Reserve whole 32-byte blocks up front. A push past the reserved capacity
    // would reallocate and free a T(n)-holding buffer without wiping it.
    let mut okm: Vec<u8> = Vec::with_capacity(length.div_ceil(32) * 32);
    // T(n-1). Empty for n = 1, because T(0) is the empty string.
    let mut t: Vec<u8> = Vec::new();
    let mut counter: u8 = 1;
    while okm.len() < length {
        // T(n) = HMAC-SHA256(key=prk, data=T(n-1) || info || n), built in one
        // exactly-sized buffer so that no concatenation temporary holds secret bytes.
        let mut data = Vec::with_capacity(t.len() + info.len() + 1);
        data.extend_from_slice(&t);
        data.extend_from_slice(info);
        data.push(counter);
        let mut t_n = hmac(prk, &data);
        sha256::secure_zero(&mut data);
        // T(n-1) is no longer needed. Wipe it before its buffer is replaced.
        sha256::secure_zero(&mut t);
        t = t_n.to_vec();
        okm.extend_from_slice(&t);
        // Wipe the `t_n` binding. Its bytes were copied into `t` and `okm` above.
        // Other compiler-generated copies of T(n) are not covered (see the `expand` doc).
        sha256::secure_zero(&mut t_n);
        counter = counter.wrapping_add(1);
    }
    // Wipe the last T(n) held in `t`.
    sha256::secure_zero(&mut t);
    // `okm` may hold up to 31 bytes past `length` from the final block. Wipe that
    // tail before truncating, because `truncate` only lowers the length and
    // leaves the bytes in the allocation.
    sha256::secure_zero(&mut okm[length..]);
    okm.truncate(length);
    okm
}
