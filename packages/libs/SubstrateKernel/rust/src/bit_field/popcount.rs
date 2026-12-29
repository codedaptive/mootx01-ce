// bit_field/popcount.rs: Hamming weight of an i64.

/// Hamming weight (population count) of `value` — the number of
/// 1-bits. Wraps `i64::count_ones()`; the count is at most 64, so the
/// `i32` cast is lossless.
#[inline]
pub fn popcount(value: i64) -> i32 {
    value.count_ones() as i32
}
