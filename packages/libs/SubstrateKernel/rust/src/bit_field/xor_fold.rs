// bit_field/xor_fold.rs: running XOR over a sequence of bitmaps.

/// XOR-fold a sequence of bitmaps — the running XOR over all values,
/// starting from zero. Used by audit-log reconstruction (cookbook
/// §5.5) and fingerprint-builder patterns.
///
/// Empty iterator returns 0 (the XOR identity).
#[inline]
pub fn xor_fold<I: IntoIterator<Item = i64>>(values: I) -> i64 {
    values.into_iter().fold(0i64, |acc, x| acc ^ x)
}
