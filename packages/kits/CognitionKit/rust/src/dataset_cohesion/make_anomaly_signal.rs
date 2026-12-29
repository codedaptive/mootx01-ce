//! The per-column anomaly-signal factory.

use super::make_categorical_rarity_signal::make_categorical_rarity_signal;
use super::make_robust_z_score_signal::make_robust_z_score_signal;
use super::DatasetColumnValue;

// MARK: - Private: per-column signal factory

/// Construct the anomaly-signal closure for a single column.
///
/// Column kind is determined from the first non-null value. All subsequent
/// non-null values are assumed to be the same kind (well-formed dataset).
/// An all-null column returns a zero-signal closure.
pub(super) fn make_anomaly_signal(
    column_values: &[&DatasetColumnValue],
) -> Box<dyn Fn(&DatasetColumnValue) -> f64> {
    let non_null: Vec<&DatasetColumnValue> = column_values
        .iter()
        .filter(|v| !matches!(v, DatasetColumnValue::Null))
        .copied()
        .collect();

    if non_null.is_empty() {
        return Box::new(|_| 0.0);
    }

    match non_null[0] {
        DatasetColumnValue::Numeric(_) => {
            let values: Vec<f64> = non_null
                .iter()
                .filter_map(|v| if let DatasetColumnValue::Numeric(d) = v { Some(*d) } else { None })
                .collect();
            make_robust_z_score_signal(values)
        }
        DatasetColumnValue::Categorical(_) => {
            let values: Vec<String> = non_null
                .iter()
                .filter_map(|v| {
                    if let DatasetColumnValue::Categorical(s) = v {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect();
            make_categorical_rarity_signal(values)
        }
        DatasetColumnValue::Null => Box::new(|_| 0.0),
    }
}
