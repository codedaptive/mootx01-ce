//! `V2VaultReconcileImportReport`: the counts an applied vault reconcile's import returned.

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultReconcileImportReport { pub drawers_written: u64, pub drawers_updated: u64, pub items_skipped: u64, pub tunnels_created: u64, pub fdc_classified: u64, pub fdc_unclassified: u64, pub drawers_skipped_unchanged: u64, pub drawers_skipped_tombstoned: u64 }
