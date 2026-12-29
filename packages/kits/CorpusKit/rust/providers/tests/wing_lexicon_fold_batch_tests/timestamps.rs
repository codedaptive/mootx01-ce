// codechi:test zit
//! The absolute instant reaches the estate in milliseconds; out-of-range seconds are refused unwritten.

use corpus_kit_providers::wing_lexicon_store::WingLexiconError;

use super::support::*;

#[test]
fn wing_lexicon_writes_the_absolute_instant_in_milliseconds() {
    // The requested absolute instant and both whole-second ISO8601 boundaries
    // must reach the estate unchanged, including the pre-epoch floor.
    for (now_secs, expected_millis) in [(9_000_000, 9_000_000_000),
        (-62_135_596_800, -62_135_596_800_000), (253_402_300_799, 253_402_300_799_000)] {
        assert_timestamp_rows(now_secs, expected_millis);
    }
}

#[test]
fn wing_lexicon_refuses_overflowing_seconds_without_writing() {
    for operation in TIMESTAMP_WRITES {
        // Adjacent whole seconds outside the ISO8601 window must be refused
        // even when their millisecond values fit in i64: SQLite clamps them.
        for now_secs in [i64::MAX, i64::MIN, i64::MAX / 1_000 + 1, i64::MIN / 1_000 - 1,
            -62_135_596_801, 253_402_300_800] {
            let (storage, _files) = sqlite();
            let (storage, store) = prepared(storage);
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                write_timestamp(operation, &storage, &store, now_secs)));
            let result = outcome.expect("out-of-range seconds must return an error, not panic");
            assert!(matches!(&result, Err(WingLexiconError::Storage(_))),
                "{operation:?} at {now_secs} must return Storage, got {result:?}");
            for table in ["corpus_provider_counts", "corpus_provider_count_references", "corpus_wing_lexicon_payload"] {
                assert!(storage.row_store().query(table, None, &[], None, None).unwrap().is_empty(),
                    "{operation:?} at {now_secs} wrote {table}");
            }
        }
    }
}
