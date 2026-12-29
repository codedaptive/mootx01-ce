//! Dataset column association-rule mining. Reuses the facet-matrix path
//! (MatrixO + SubstrateML `mine_association_rules`) over caller-supplied
//! column-value rows.
//!
//! ## Design
//! Each (column, value) pair is a presence item in one MatrixO row, so one
//! dataset row is one transaction. Labels read "columnName:value", and rules
//! read as "columnA:X often co-occurs with columnB:Y in the same row."
//!
//! ## Null handling
//! Callers must exclude null-valued columns from the row map before calling
//! `run_dataset_associations`. Null values have no label and add no item.
//!
//! ## Label cap
//! At most 64 distinct labels are indexed, in alphabetical order. If there are
//! more, `label_overflow` is set and the first 64 are kept.
//!
//! ## Support/confidence semantics
//! The engine is `mine_association_rules`, the same one `association_rules_recipe`
//! uses. Thresholds are caller-supplied; zero thresholds return all rules.

mod dataset_associations_output;
mod run_dataset_associations;

pub use dataset_associations_output::DatasetAssociationsOutput;
pub use run_dataset_associations::run_dataset_associations;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
