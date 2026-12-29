//! `V2PalaceImportReport`: the receipt of a palace import.

use std::collections::BTreeMap;

use super::V2MaintenanceReport;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2PalaceImportReport { pub drawers_written: u64, pub drawers_updated: u64, pub drawers_skipped_unchanged: u64, pub drawers_skipped_tombstoned: u64, pub drawers_skipped_partial_write: u64, pub tunnels_created: u64, pub items_skipped: u64, pub fdc_classified: u64, pub fdc_unclassified: u64, pub fields_dropped: BTreeMap<String, u64>, pub enqueued_for_encode: u64, pub maintenance: Option<V2MaintenanceReport> }
