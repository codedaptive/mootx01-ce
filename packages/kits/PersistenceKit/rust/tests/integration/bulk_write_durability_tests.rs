//! Durability brackets on a real SQLite file.
#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::{open_storage, report_rows, row, scratch_path};
use persistence_kit::{BulkWriteOptions, IsolationLevel, Storage, StorageError};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn bulk_write_durability() {
    report_rows(&[
        ("default", 0),
        ("relaxed", 1),
        ("body error", 2),
        ("relaxed outer, durable inner", 3),
        ("durable outer, relaxed inner", 4),
        ("body panic", 5),
    ], |name, case| {
        let path = scratch_path();
        let storage = open_storage(&path);
        assert_eq!(storage.synchronous_level().unwrap(), 1, "{name}: initial level");

        match case {
            0 => storage.with_bulk_writes(&mut || {
                assert_eq!(storage.synchronous_level()?, 1, "{name}: inside");
                Ok(())
            }).unwrap(),
            1 => storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
                assert_eq!(storage.synchronous_level()?, 0, "{name}: inside");
                Ok(())
            }).unwrap(),
            2 => {
                let result = storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
                    Err(StorageError::BackendError { underlying: "boom".into() })
                });
                assert_eq!(result, Err(StorageError::BackendError { underlying: "boom".into() }), "{name}: body error");
            }
            3 => storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
                storage.with_bulk_writes_options(BulkWriteOptions::DURABLE, &mut || {
                    assert_eq!(storage.synchronous_level()?, 0, "{name}: inner");
                    Ok(())
                })?;
                assert_eq!(storage.synchronous_level()?, 0, "{name}: outer after inner");
                Ok(())
            }).unwrap(),
            4 => storage.with_bulk_writes_options(BulkWriteOptions::DURABLE, &mut || {
                storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
                    assert_eq!(storage.synchronous_level()?, 1, "{name}: inner");
                    Ok(())
                })?;
                assert_eq!(storage.synchronous_level()?, 1, "{name}: outer after inner");
                Ok(())
            }).unwrap(),
            5 => {
                let caught = catch_unwind(AssertUnwindSafe(|| {
                    storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
                        panic!("body panic")
                    })
                }));
                assert!(caught.is_err(), "{name}: panic must propagate");
                assert_eq!(storage.synchronous_level().unwrap(), 1, "{name}: after panic");
                storage.with_bulk_writes(&mut || {
                    assert_eq!(storage.synchronous_level()?, 1, "{name}: later bracket");
                    Ok(())
                }).unwrap();
            }
            _ => unreachable!(),
        }
        assert_eq!(storage.synchronous_level().unwrap(), 1, "{name}: after close");
    });
}

#[test]
fn a_failed_restore_refuses_writes_until_its_retry_succeeds() {
    report_rows(&[("plain write", 0), ("transaction", 1), ("body error", 2), ("close with pending restore", 3)], |name, case| {
        let path = scratch_path();
        let storage = open_storage(&path);
        let checkpoints_before = storage.bulk_write_checkpoint_count();
        storage.fail_next_synchronous_restores(if case == 2 { 1 } else { 2 });
        let error = storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
            if case == 3 {
                for id in ["one", "two", "three"] {
                    storage.row_store().insert("bulk", row(id))?;
                }
            }
            if case == 2 {
                Err(StorageError::BackendError { underlying: "boom".into() })
            } else {
                Ok(())
            }
        }).unwrap_err();
        assert_eq!(storage.bulk_write_checkpoint_count() - checkpoints_before, 0, "{name}: failed close checkpoint delta");
        match error {
            StorageError::BackendError { underlying } => {
                assert!(underlying.contains("synchronous restore"), "{name}: {underlying}");
                if case == 2 { assert!(underlying.contains("boom"), "{name}: {underlying}"); }
            }
            other => panic!("{name}: expected BackendError, got {other:?}"),
        }
        assert_eq!(storage.synchronous_level().unwrap(), 0, "{name}: failed close");
        if case == 3 {
            storage.close().unwrap();
            drop(storage);
            let wal = format!("{}-wal", path.as_str());
            assert!(std::fs::metadata(&wal).unwrap_or_else(|error| panic!("{name}: {wal}: {error}")).len() > 0, "{name}: WAL must retain frames");
            return;
        }
        assert_eq!(storage.row_store().count("bulk", None).unwrap(), 0, "{name}: initial count");

        if case != 2 {
            let mut block_ran = false;
            let result = if case == 1 {
                storage.transaction(IsolationLevel::Serializable, &mut |tx| {
                    block_ran = true;
                    tx.row_store().insert("bulk", row("refused"))?;
                    Ok(())
                })
            } else {
                storage.row_store().insert("bulk", row("refused")).map(|_| ())
            };
            match result.unwrap_err() {
                StorageError::BackendError { underlying } => {
                    assert!(underlying.contains("synchronous restore"), "{name}: {underlying}");
                }
                other => panic!("{name}: expected BackendError, got {other:?}"),
            }
            if case == 1 { assert!(!block_ran, "{name}: refused transaction ran its block"); }
            assert_eq!(storage.row_store().count("bulk", None).unwrap(), 0, "{name}: refused write");
            assert_eq!(storage.synchronous_level().unwrap(), 0, "{name}: failed retry");
        }

        if case == 1 {
            storage.transaction(IsolationLevel::Serializable, &mut |tx| {
                tx.row_store().insert("bulk", row("accepted"))?;
                Ok(())
            }).unwrap();
        } else {
            storage.row_store().insert("bulk", row("accepted")).unwrap();
        }
        assert_eq!(storage.synchronous_level().unwrap(), 1, "{name}: successful retry");
        assert_eq!(storage.row_store().count("bulk", None).unwrap(), 1, "{name}: accepted write");
        assert_eq!(storage.bulk_write_checkpoint_count() - checkpoints_before, 0, "{name}: successful retry checkpoint delta");
    });
}
