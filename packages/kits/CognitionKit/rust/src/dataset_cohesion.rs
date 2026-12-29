//! Dataset column-value anomaly scorer (DatasetCohesion).
//!
//! Distinct from `contradiction_recipe`, which finds odd-one-out drawers by
//! content shingle similarity. This scorer works over the numeric and
//! categorical column values of one dataset, using robust statistics and
//! information-theoretic rarity.
//!
//! ## Algorithm
//!
//! ### Numeric columns — robust z-score
//!
//! ```text
//! anomaly_signal(x) = |x - median| / (1.4826 × MAD)
//! ```
//!
//! where `MAD = median(|x_i - median(x)|)`.
//!
//! The 1.4826 consistency factor is `1 / Φ⁻¹(0.75)`, where Φ is the standard
//! normal CDF. For a normally distributed variable, `E[MAD] = σ/1.4826`, so
//! scaled MAD ≈ σ. Using MAD rather than standard deviation makes the estimator
//! breakdown-point-robust: a single outlier cannot inflate the spread estimate
//! and mask other anomalies (50% breakdown point vs 0% for std dev).
//!
//! When scaled MAD = 0 (zero-variation column: all non-null values identical),
//! all anomaly signals for that column are 0.0 — the column offers no
//! discrimination power.
//!
//! ### Categorical columns — information-theoretic rarity
//!
//! ```text
//! anomaly_signal(v) = -log2(count(v) / total_non_null)
//! ```
//!
//! Rare values have high rarity (high anomaly signal). A value not seen during
//! column statistics gets signal 0.0.
//!
//! ### Per-row score
//!
//! ```text
//! score(row) = Σ_columns anomaly_signal(column_value_for_row)
//! ```
//!
//! Null values in a row contribute 0.0 (excluded from column statistics and
//! carry no anomaly signal).
//!
//! ### Float discipline
//!
//! All arithmetic uses `f64`. No `f32` is used anywhere in this scorer.
//! Median, MAD, `f64::log2`, division: all f64.

mod dataset_cohesion_output;
mod dataset_column_value;
mod make_anomaly_signal;
mod make_categorical_rarity_signal;
mod make_robust_z_score_signal;
mod row_anomaly_score;
mod run_dataset_cohesion;
mod scan_cap;

pub use dataset_cohesion_output::DatasetCohesionOutput;
pub use dataset_column_value::DatasetColumnValue;
pub use row_anomaly_score::RowAnomalyScore;
pub use run_dataset_cohesion::run_dataset_cohesion;
pub use scan_cap::SCAN_CAP;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
