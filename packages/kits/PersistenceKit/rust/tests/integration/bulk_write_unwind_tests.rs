//! Unwind closes SQLite write windows on a real SQLite file, so these are integration tests.
#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::{open_storage, report_rows, row, scratch_path, write_and_count};
use persistence_kit::sqlite::BULK_WRITE_WAL_PAGES;
use persistence_kit::{IsolationLevel, Storage};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn bulk_write_unwind_closes_bracket_and_propagates_panic() {
    report_rows(&[("plain", 0), ("poisoned lock", 1), ("nested", 2), ("transaction", 3)], |name, case| {
        let path = scratch_path();
        let storage = open_storage(&path);
        if case == 2 {
            storage.with_bulk_writes(&mut || {
                let caught = catch_unwind(AssertUnwindSafe(|| {
                    storage.with_bulk_writes(&mut || panic!("body panic"))
                }));
                assert!(caught.is_err(), "{name}: inner panic must propagate");
                assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), BULK_WRITE_WAL_PAGES, "{name}: inner close keeps bulk threshold");
                assert_eq!(storage.bulk_write_checkpoint_count(), 0, "{name}: inner close does not checkpoint");
                Ok(())
            }).unwrap_or_else(|e| panic!("{name}: outer close failed: {e:?}"));
        } else {
            let caught = catch_unwind(AssertUnwindSafe(|| {
                storage.with_bulk_writes(&mut || match case {
                    0 => panic!("body panic"),
                    1 => storage.panic_holding_connection_lock(),
                    3 => storage.transaction(IsolationLevel::Serializable, &mut |tx| {
                        tx.row_store().insert("bulk", row("rolled-back"))?;
                        panic!("body panic")
                    }),
                    _ => unreachable!(),
                })
            }));
            assert!(caught.is_err(), "{name}: panic must propagate");
            if case == 3 {
                assert_eq!(caught.unwrap_err().downcast_ref::<&str>(), Some(&"body panic"), "{name}: transaction reached its panic");
                assert_eq!(storage.row_store().count("bulk", None).unwrap_or_else(|e| panic!("{name}: {e:?}")), 0, "{name}: transaction row rolled back");
            }
        }
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), 1000, "{name}: resting threshold");
        assert_eq!(storage.bulk_write_checkpoint_count(), 1, "{name}: outer close checkpoints once");
        write_and_count(&storage, name);
        storage.with_bulk_writes(&mut || {
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), BULK_WRITE_WAL_PAGES, "{name}: later bracket raises threshold");
            Ok(())
        }).unwrap_or_else(|e| panic!("{name}: later bracket failed: {e:?}"));
        assert_eq!(storage.bulk_write_checkpoint_count(), 2, "{name}: later close checkpoints once");
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), 1000, "{name}: later close restores threshold");
    });
}

#[test]
fn bulk_write_unwind_deferred_window_restores_without_checkpoint() {
    report_rows(&[("plain", false), ("poisoned lock", true)], |name, poison| {
        let path = scratch_path();
        let storage = open_storage(&path);
        let caught = catch_unwind(AssertUnwindSafe(|| {
            storage.with_deferred_checkpoints(4000, &mut || {
                if poison { storage.panic_holding_connection_lock(); }
                panic!("body panic")
            })
        }));
        assert!(caught.is_err(), "{name}: panic must propagate");
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), 1000, "{name}: resting threshold");
        assert_eq!(storage.bulk_write_checkpoint_count(), 0, "{name}: no checkpoint on unwind");
        write_and_count(&storage, name);
        storage.with_deferred_checkpoints(4000, &mut || {
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), 4000, "{name}: later window raises threshold");
            Ok(())
        }).unwrap_or_else(|e| panic!("{name}: later window failed: {e:?}"));
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap_or_else(|e| panic!("{name}: {e:?}")), 1000, "{name}: later window restores threshold");
        assert_eq!(storage.bulk_write_checkpoint_count(), 0, "{name}: no checkpoint on later close");
    });
}
