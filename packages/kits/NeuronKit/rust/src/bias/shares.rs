// bias/shares.rs
//
// The `shares` function.

use std::collections::HashMap;

/// Normalise `(label, mass)` pairs to shares summing to 1 (a side with no mass
/// yields an empty map ⇒ all shares 0).
pub(super) fn shares(items: &[(String, f64)]) -> HashMap<String, f64> {
    let total: f64 = items.iter().map(|(_, m)| m).sum();
    if total <= 0.0 {
        return HashMap::new();
    }
    let mut out: HashMap<String, f64> = HashMap::new();
    for (label, mass) in items {
        *out.entry(label.clone()).or_insert(0.0) += mass / total;
    }
    out
}
