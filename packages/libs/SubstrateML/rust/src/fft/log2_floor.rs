// fft/log2_floor.rs
//
// `log2_floor`.

#[inline]
pub(super) fn log2_floor(x: usize) -> usize {
    assert!(x > 0, "log2_floor undefined for non-positive");
    let mut v = x;
    let mut r = 0usize;
    while v > 1 {
        v >>= 1;
        r += 1;
    }
    r
}
