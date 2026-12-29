// codechi:test zut
//! `audit_table_exists` and `checkpoint_wal` give the base's answer.

use std::sync::Arc;
use persistence_kit::*;
use super::support::{CHECKPOINT_ANSWER, wrappers, recording};

#[test]
fn audit_table_exists_forwards_the_bases_answer() {
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        for outcome in [
            Ok(true),
            Err(StorageError::BackendError { underlying: "audit_table_exists: catalog read refused".into() }),
        ] {
            let mut base = recording(false, None);
            Arc::get_mut(&mut base).unwrap().audit = Some(outcome.clone());
            let as_storage: Arc<dyn Storage> = base.clone();
            let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
            actual.push((name, wrapper.audit_table_exists(), base.calls()));
            expected.push((name, outcome, vec!["audit_table_exists".to_string()]));
        }
    }
    assert_eq!(actual, expected);
}

/// Each wrapper hands the checkpoint mode to its base and returns the base's
/// answer; the trait default answers `WalCheckpointResult::NO_WAL`, which would
/// hide the base's own checkpoint.
#[test]
fn checkpoint_wal_forwards_the_mode_and_the_bases_answer() {
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        for (mode, call) in [
            (WalCheckpointMode::Passive, "checkpoint_wal Passive"),
            (WalCheckpointMode::Truncate, "checkpoint_wal Truncate"),
        ] {
            let base = recording(false, None);
            let as_storage: Arc<dyn Storage> = base.clone();
            let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
            actual.push((name, mode, wrapper.checkpoint_wal(mode), base.calls()));
            expected.push((name, mode, Ok(CHECKPOINT_ANSWER), vec![call.to_string()]));
        }
    }
    assert_eq!(actual, expected);
}
