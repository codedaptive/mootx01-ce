// codechi:test rit
use super::*;
use super::pre_read_faults::open_one_with_faulting_storage;
use super::support::*;
use persistence_kit::{StorageError, StorageErrorClass};

#[test]
fn capture_batch_storage_fault_keeps_class() {
    let (mut coord, handle, cell) = open_one_with_faulting_storage("nodes");
    cell.arm(StorageError::TransactionConflict { detail: "batch fault".into() });
    let error = coord.capture_batch(&handle, vec![cap_frame("batch fault")], NOW)
        .expect_err("the batch root read must fail");
    match error {
        VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason }) => {
            assert_eq!(verb, "captureBatch");
            assert_eq!(class, StorageErrorClass::TransactionConflict);
            assert_eq!(reason, "transaction conflict: batch fault");
        }
        other => panic!("expected storage failure, got {other:?}"),
    }
}
