// codechi:test zit
//! A conformer without schema_ledger_version_for gets the trait default.

use crate::table_exists_tests::MinimalConformer;
use persistence_kit::error::StorageError;
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// G13: a conformer that implements only the required members gets the default.
// ─────────────────────────────────────────────────────────────────

/// A conformer that does not implement `schema_ledger_version_for` reports
/// `FeatureGated("schemaLedgerVersion")`.
#[test]
fn a_conformer_without_schema_ledger_version_for_reports_feature_gated() {
    let conformer = MinimalConformer::new();
    assert_eq!(
        conformer.schema_ledger_version_for(KIT),
        Err(StorageError::FeatureGated { feature: "schemaLedgerVersion".to_string() })
    );
}
