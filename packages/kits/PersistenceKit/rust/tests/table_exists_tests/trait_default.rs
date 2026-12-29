// codechi:test zit
//! A conformer that implements no table_exists gets the trait default.

use persistence_kit::error::StorageError;
use persistence_kit::Storage;
use super::minimal_conformer::*;

#[test]
fn a_conformer_that_implements_no_database_has_user_tables_reports_feature_gated() {
    assert_eq!(
        MinimalConformer::new().database_has_user_tables(),
        Err(StorageError::FeatureGated { feature: "databaseHasUserTables".to_string() })
    );
}

/// A conformer that implements neither new method reports `table_exists` as
/// `FeatureGated("tableExists")`.
#[test]
fn a_conformer_that_implements_no_table_exists_reports_feature_gated() {
    let conformer = MinimalConformer::new();
    assert_eq!(
        conformer.table_exists("t"),
        Err(StorageError::FeatureGated { feature: "tableExists".to_string() })
    );
}
