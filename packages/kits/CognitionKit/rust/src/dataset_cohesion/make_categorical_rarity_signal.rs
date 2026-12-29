//! The categorical-column signal (rarity).

use std::collections::HashMap;

use super::DatasetColumnValue;

// MARK: - Private: categorical signal (rarity)

/// Build a categorical rarity signal closure.
///
/// `rarity(v) = -log2(count(v) / total_non_null)`
///
/// Rare values yield high rarity (high anomaly signal). Values not seen
/// during column statistics get signal 0.0.
pub(super) fn make_categorical_rarity_signal(values: Vec<String>) -> Box<dyn Fn(&DatasetColumnValue) -> f64> {
    let total = values.len() as f64;
    let mut freq: HashMap<String, usize> = HashMap::new();
    for v in &values {
        *freq.entry(v.clone()).or_insert(0) += 1;
    }

    Box::new(move |value: &DatasetColumnValue| match value {
        DatasetColumnValue::Categorical(s) => {
            match freq.get(s) {
                Some(&count) => {
                    let p = count as f64 / total;
                    // -log2(p) is the self-information (rarity) of this value.
                    // f64::log2 is correctly rounded on ARM64.
                    -p.log2()
                }
                None => 0.0, // unseen value: treat as non-anomalous
            }
        }
        _ => 0.0,
    })
}
