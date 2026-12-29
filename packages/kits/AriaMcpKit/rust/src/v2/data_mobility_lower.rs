//! Direct lower adapter for the data-mobility surface.
//!
//! This adapter has no runner dependency. It uses the typed VaultKit
//! snapshots exposed by `vault_tools` and deliberately refuses the operations
//! whose only current Rust implementation remains a private runner.

mod admit_served_drawers;
mod direct_data_mobility_lower;
mod direct_data_mobility_lower_impl;
mod direct_data_mobility_lower_maintenance;
mod direct_data_mobility_lower_reclassify_fdc_scorer;
mod direct_data_mobility_lower_v2_data_mobility_lower;
mod json_import_lower_error;
mod reindex_kit_lanes;
mod vault_import_lower_error;
#[cfg(test)]
mod direct_data_mobility_lower_tests;
#[cfg(test)]
mod json_import_lower_error_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod vault_import_lower_error_tests;

pub use direct_data_mobility_lower::DirectDataMobilityLower;
pub(crate) use vault_import_lower_error::vault_import_lower_error;
