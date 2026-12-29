// fft/bit_reverse.rs
//
// `bit_reverse`.

// Helpers

#[inline]
pub(super) fn bit_reverse(x: usize, width: usize) -> usize {
    let mut v = x;
    let mut r = 0usize;
    for _ in 0..width {
        r = (r << 1) | (v & 1);
        v >>= 1;
    }
    r
}
