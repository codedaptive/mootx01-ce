// bias/representation_bias.rs
//
// The `representation_bias` function.

use std::collections::BTreeSet;

use super::CategoryBias;
use super::shares::shares;

/// Signed representation bias of `estate` against `reference`, per category over
/// the UNION of both label sets. A category present only in the reference gets
/// estate share 0 (strongly negative = avoided). Sorted by bias descending —
/// most over-represented first, most avoided last, ties by ascending label.
/// Both empty ⇒ empty (C-16).
pub fn representation_bias(
    estate: &[(String, f64)],
    reference: &[(String, f64)],
) -> Vec<CategoryBias> {
    let estate_shares = shares(estate);
    let reference_shares = shares(reference);

    let labels: BTreeSet<&String> = estate_shares
        .keys()
        .chain(reference_shares.keys())
        .collect();
    if labels.is_empty() {
        return Vec::new();
    }

    let mut out: Vec<CategoryBias> = labels
        .into_iter()
        .map(|label| {
            let e = *estate_shares.get(label).unwrap_or(&0.0);
            let r = *reference_shares.get(label).unwrap_or(&0.0);
            CategoryBias {
                label: label.clone(),
                estate_share: e,
                reference_share: r,
                bias: e - r,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.bias
            .partial_cmp(&a.bias)
            .unwrap_or(std::cmp::Ordering::Equal) // descending bias
            .then_with(|| a.label.cmp(&b.label)) // ties: ascending label
    });
    out
}
