use crate::fingerprint256::Fingerprint256;

use super::similarity;

/// Jaccard distance in [0, 1]: `1 - similarity`.
pub fn distance(a: &Fingerprint256, b: &Fingerprint256) -> f64 {
    1.0 - similarity(a, b)
}
