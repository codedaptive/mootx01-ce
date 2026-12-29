// codechi:test zit
//! A conformer that implements no open_existing gets the trait default.

use crate::table_exists_tests::MinimalConformer;
use persistence_kit::error::StorageError;
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// A conformer that implements neither new method gets the trait default.
// ─────────────────────────────────────────────────────────────────

/// A conformer that implements neither new method reports `open_existing` as
/// `FeatureGated("readOnlySchemaRegistration")`.
#[test]
fn a_conformer_that_implements_no_open_existing_reports_feature_gated() {
    let conformer = MinimalConformer::new();
    assert_eq!(
        conformer.open_existing(&legacy_at(3)),
        Err(StorageError::FeatureGated { feature: "readOnlySchemaRegistration".to_string() })
    );
}
