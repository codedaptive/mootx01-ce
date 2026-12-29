use super::Fingerprint256;

/// Pairwise `zip4` across two equal-length slices of fingerprints.
/// Returns `Vec::new()` when the slices differ in length
/// (caller-defensive; in debug builds this asserts).
#[inline]
pub fn zip4_batch<F: Fn(u64, u64) -> u64>(
    a: &[Fingerprint256],
    b: &[Fingerprint256],
    op: F,
) -> Vec<Fingerprint256> {
    debug_assert_eq!(
        a.len(),
        b.len(),
        "zip4_batch requires equal-length inputs"
    );
    if a.len() != b.len() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(a.len());
    for i in 0..a.len() {
        out.push(a[i].zip4(&b[i], &op));
    }
    out
}
