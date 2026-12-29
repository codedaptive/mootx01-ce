use super::Fingerprint256;

/// `map4` across a slice of fingerprints.
#[inline]
pub fn map4_batch<F: Fn(u64) -> u64>(
    xs: &[Fingerprint256],
    op: F,
) -> Vec<Fingerprint256> {
    let mut out = Vec::with_capacity(xs.len());
    for x in xs {
        out.push(x.map4(&op));
    }
    out
}
