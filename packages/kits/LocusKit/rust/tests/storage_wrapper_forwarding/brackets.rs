// codechi:test zut
//! The bulk-write options and the index-drop bracket reach the base.

use std::sync::Arc;
use persistence_kit::*;
use super::support::{wrappers, recording};

fn assert_forwards_bulk_write_options(name: &str) {
    let base = recording(false, None);
    let as_storage: Arc<dyn Storage> = base.clone();
    let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
    let mut runs = 0;
    let result = wrapper.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
        runs += 1;
        Ok(())
    });
    assert_eq!(result, Ok(()));
    assert_eq!(runs, 1);
    assert_eq!(base.calls(), vec!["with_bulk_writes_options relaxes_durability=true".to_string()]);
}

#[test]
fn inbound_bulk_write_options_reach_the_base() {
    assert_forwards_bulk_write_options("InboundSyncStorage");
}

#[test]
fn sensitivity_bulk_write_options_reach_the_base() {
    assert_forwards_bulk_write_options("SensitivityFilteredStorage");
}

#[test]
fn with_indices_dropped_forwards_the_block_and_names() {
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        for (case, result) in [
            ("error", Some(Err(StorageError::BackendError { underlying: "block failed".into() }))),
            ("panic", None),
        ] {
            let base = recording(false, None);
            let as_storage: Arc<dyn Storage> = base.clone();
            let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
            let mut runs = 0;
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                wrapper.with_indices_dropped(&["idx_a", "idx_b"], &mut || {
                    runs += 1;
                    match case {
                        "error" => Err(StorageError::BackendError { underlying: "block failed".into() }),
                        _ => panic!("block panicked"),
                    }
                })
            }));
            actual.push((name, case, outcome.ok(), runs, base.calls()));
            expected.push((name, case, result, 1, vec!["with_indices_dropped idx_a,idx_b".to_string()]));
        }
    }
    assert_eq!(actual, expected);
}
