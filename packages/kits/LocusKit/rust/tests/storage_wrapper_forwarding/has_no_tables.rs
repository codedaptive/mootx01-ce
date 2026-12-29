// codechi:test zut
//! `has_no_tables` passes the base's answer through unchanged (PERSISTENCEKIT_SPEC B-34).

use std::sync::Arc;
use persistence_kit::*;
use super::support::{wrappers, recording};

/// The named wrapper answers `has_no_tables` with the scripted `outcome` of its
/// base, unchanged, and reaches the base exactly once (PERSISTENCEKIT_SPEC B-34).
/// The trait default answers `FeatureGated`, which would hide an empty database
/// or a failed catalog read from a caller holding the seam.
fn assert_forwards_has_no_tables(name: &str, outcome: StorageResult<bool>) {
    let base = recording(false, Some(outcome.clone()));
    let as_storage: Arc<dyn Storage> = base.clone();
    let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
    assert_eq!(wrapper.has_no_tables(), outcome, "{name}: the wrapper returns the base's has_no_tables unchanged");
    assert_eq!(base.calls(), vec!["has_no_tables".to_string()], "{name}: one call reached the base");
}

/// InboundSyncStorage passes a base's `Ok(true)`, no tables at all, through unchanged.
#[test]
fn inbound_has_no_tables_true() {
    assert_forwards_has_no_tables("InboundSyncStorage", Ok(true));
}

/// InboundSyncStorage passes a base's `Ok(false)`, tables present, through unchanged.
#[test]
fn inbound_has_no_tables_false() {
    assert_forwards_has_no_tables("InboundSyncStorage", Ok(false));
}

/// InboundSyncStorage passes a base's structured error through unchanged, never as a default.
#[test]
fn inbound_has_no_tables_error() {
    assert_forwards_has_no_tables("InboundSyncStorage", Err(StorageError::BackendError {
        underlying: "has_no_tables: catalog read refused".into(),
    }));
}

/// SensitivityFilteredStorage passes a base's `Ok(true)`, no tables at all, through unchanged.
#[test]
fn sensitivity_has_no_tables_true() {
    assert_forwards_has_no_tables("SensitivityFilteredStorage", Ok(true));
}

/// SensitivityFilteredStorage passes a base's `Ok(false)`, tables present, through unchanged.
#[test]
fn sensitivity_has_no_tables_false() {
    assert_forwards_has_no_tables("SensitivityFilteredStorage", Ok(false));
}

/// SensitivityFilteredStorage passes a base's structured error through unchanged, never as a default.
#[test]
fn sensitivity_has_no_tables_error() {
    assert_forwards_has_no_tables("SensitivityFilteredStorage", Err(StorageError::BackendError {
        underlying: "has_no_tables: catalog read refused".into(),
    }));
}
