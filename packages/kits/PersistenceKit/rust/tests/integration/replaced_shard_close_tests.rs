#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::scratch_path;
use crate::replaced_file_close_support::{read_only, report_outcomes, rows, Outcome, Replacement};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteShard};
use uuid::Uuid;

#[test]
fn replaced_shard_close() {
    report_outcomes(&[
        ("rename_over b_held written", (false, true, true)),
        ("rename_over b_held never_written", (false, true, false)),
        ("rename_over b_closed written", (false, false, true)),
        ("rename_over b_closed never_written", (false, false, false)),
        ("delete_and_recreate b_held written", (true, true, true)),
        ("delete_and_recreate b_held never_written", (true, true, false)),
        ("delete_and_recreate b_closed written", (true, false, true)),
        ("delete_and_recreate b_closed never_written", (true, false, false)),
    ], |name, (delete, held, written)| {
        let path = scratch_path();
        let p = path.as_str();
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: p.into(), busy_timeout_secs: 5.0,
        });
        let shard = SqliteShard::create(p, &config).unwrap();
        if written {
            shard.exec("CREATE TABLE a_rows(id TEXT PRIMARY KEY); INSERT INTO a_rows VALUES ('a-one'), ('a-two');").unwrap();
        }
        let reader = read_only(p);
        let pages: i64 = reader.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
        eprintln!("shard page_count {name}: {pages}");
        assert!(pages > 0, "{name}: shard page_count={pages}");
        if written {
            assert_eq!(rows(&reader, "SELECT id FROM a_rows ORDER BY id"), ["a-one", "a-two"], "{name}: shard rows");
        }
        drop(reader);
        let replacement = Replacement::build(p, &path.scratch().file("replacement.sqlite"), name);
        let outcome = replacement.replace(delete, name);
        if !matches!(outcome, Outcome::Green) {
            if written && matches!(outcome, Outcome::Refused) {
                assert_eq!(rows(&read_only(p), "SELECT id FROM a_rows ORDER BY id"), ["a-one", "a-two"], "{name}: shard rows after refusal");
            }
            shard.close().unwrap();
            replacement.verify_partial(&outcome, name);
            return outcome;
        }
        let (holder, wal_len) = replacement.hold(held, name);
        shard.close().unwrap();
        replacement.verify(holder, wal_len, name);
        Outcome::Green
    });
}
