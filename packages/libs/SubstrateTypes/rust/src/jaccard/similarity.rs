use crate::fingerprint256::Fingerprint256;

/// Jaccard similarity in [0, 1].
pub fn similarity(a: &Fingerprint256, b: &Fingerprint256) -> f64 {
    let union_count = a.zip4(b, |x, y| x | y).popcount();
    if union_count == 0 {
        return 0.0;
    }
    let intersection_count = a.zip4(b, |x, y| x & y).popcount();
    f64::from(intersection_count) / f64::from(union_count)
}
