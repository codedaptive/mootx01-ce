//! Unwinding index-drop windows on a real SQLite estate.
#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::report_rows;
use crate::with_indices_dropped_support::{index_sql, open_storage, scratch_path, A, B};
use persistence_kit::{Storage, StorageError};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn with_indices_dropped_unwind_closes_windows_and_propagates_panic() {
    report_rows(&[("plain", 0), ("poisoned lock", 1), ("nested", 2)], |name, case| {
        let path = scratch_path();
        let storage = open_storage(&path);
        if case == 2 {
            storage.with_indices_dropped(&[A], &mut || {
                let caught = catch_unwind(AssertUnwindSafe(|| {
                    storage.with_indices_dropped(&[A, B], &mut || panic!("body panic"))
                }));
                assert!(caught.is_err(), "{name}: inner panic must propagate");
                assert!(index_sql(&path, A).is_none(), "{name}: outer still holds A");
                assert_eq!(index_sql(&path, B).as_deref(), Some("CREATE INDEX \"idx_b\" ON \"items\" (\"b\")"), "{name}: inner close recreates B");
                Ok(())
            }).unwrap_or_else(|e| panic!("{name}: outer close failed: {e:?}"));
        } else {
            let caught = catch_unwind(AssertUnwindSafe(|| {
                storage.with_indices_dropped(&[A, B], &mut || match case {
                    0 => panic!("body panic"),
                    1 => storage.panic_holding_connection_lock(),
                    _ => unreachable!(),
                })
            }));
            assert!(caught.is_err(), "{name}: panic must propagate");
        }
        assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"), "{name}: close recreates A");
        assert_eq!(index_sql(&path, B).as_deref(), Some("CREATE INDEX \"idx_b\" ON \"items\" (\"b\")"), "{name}: close recreates B");
        storage.with_indices_dropped(&[A, B], &mut || {
            assert!(index_sql(&path, A).is_none(), "{name}: later window drops A");
            assert!(index_sql(&path, B).is_none(), "{name}: later window drops B");
            Ok(())
        }).unwrap_or_else(|e| panic!("{name}: later window failed: {e:?}"));
        assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"), "{name}: later close recreates A");
        assert_eq!(index_sql(&path, B).as_deref(), Some("CREATE INDEX \"idx_b\" ON \"items\" (\"b\")"), "{name}: later close recreates B");
        assert_eq!(storage.row_store().count("items", None).unwrap_or_else(|e| panic!("{name}: read failed: {e:?}")), 0, "{name}: storage is usable");
    });
}

#[test]
fn with_indices_dropped_unwind_refuses_a_lock_poisoned_at_entry() {
    let path = scratch_path();
    let storage = open_storage(&path);
    assert!(catch_unwind(AssertUnwindSafe(|| storage.panic_holding_connection_lock())).is_err());
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A], &mut || {
        ran = true;
        Ok(())
    });
    assert_eq!(result, Err(StorageError::BackendError {
        underlying: "with_indices_dropped: the connection lock is poisoned".into(),
    }));
    assert!(!ran, "block must not run");
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
}
