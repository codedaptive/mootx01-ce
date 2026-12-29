//! Test setup for dataset_cohesion: column-value builders and the 10-row conformance fixture.

use super::DatasetColumnValue;

pub(super) fn cat(s: &str) -> DatasetColumnValue { DatasetColumnValue::Categorical(s.to_string()) }
pub(super) fn num(v: f64) -> DatasetColumnValue { DatasetColumnValue::Numeric(v) }
pub(super) fn null() -> DatasetColumnValue { DatasetColumnValue::Null }

/// Build the 10-row fixture matching dataset_vectors.json cohesion rows.
/// Column order: [score (Numeric), category (Categorical), label (Categorical)].
pub(super) fn fixture_rows() -> Vec<Vec<DatasetColumnValue>> {
    vec![
        vec![num(2.0),   cat("A"), cat("αλφα")],
        vec![num(2.0),   cat("A"), cat("αλφα")],
        vec![num(2.0),   cat("A"), cat("αλφα")],
        vec![num(6.0),   cat("A"), cat("αλφα")],
        vec![num(6.0),   cat("A"), cat("αλφα")],
        vec![num(6.0),   cat("A"), cat("αλφα")],
        vec![num(10.0),  cat("B"), cat("βήτα")],
        vec![num(10.0),  cat("B"), cat("βήτα")],
        vec![num(10.0),  cat("B"), cat("βήτα")],
        vec![num(100.0), cat("C"), cat("γάμα")],
    ]
}
