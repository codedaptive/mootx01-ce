#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::scratch_path;
use crate::replaced_file_close_support::{active_storage, read_only, report_outcomes, rows, Outcome, Replacement};
use persistence_kit::{BulkWriteOptions, Storage};

#[test]
fn replaced_file_bulk_restore_close() {
    report_outcomes(&[
        ("rename_over b_held", (false, true)),
        ("rename_over b_closed", (false, false)),
        ("delete_and_recreate b_held", (true, true)),
        ("delete_and_recreate b_closed", (true, false)),
    ], |name, (delete, held)| {
        let path = scratch_path();
        let p = path.as_str();
        let storage = active_storage(p, true);
        assert_eq!(rows(&read_only(p), "SELECT row_id FROM bulk ORDER BY row_id"), ["a-one", "a-two"], "{name}: A committed rows");
        storage.fail_next_synchronous_restores(2);
        let error = storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || Ok(())).unwrap_err();
        assert!(format!("{error:?}").contains("synchronous restore"), "{name}: {error:?}");
        let replacement = Replacement::build(p, &path.scratch().file("replacement.sqlite"), name);
        let outcome = replacement.replace(delete, name);
        if !matches!(outcome, Outcome::Green) {
            if matches!(outcome, Outcome::Refused) {
                assert_eq!(storage.row_store().count("bulk", None).unwrap(), 2, "{name}: A rows after refusal");
            }
            Storage::close(&storage).unwrap();
            drop(storage);
            replacement.verify_partial(&outcome, name);
            return outcome;
        }
        let (holder, wal_len) = replacement.hold(held, name);
        Storage::close(&storage).unwrap();
        drop(storage);
        replacement.verify(holder, wal_len, name);
        Outcome::Green
    });
}
