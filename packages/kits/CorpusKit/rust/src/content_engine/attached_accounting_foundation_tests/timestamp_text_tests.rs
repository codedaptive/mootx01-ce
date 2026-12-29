// codechi:test rit
// timestamp_text_tests.rs: work and checkpoint rows refuse non-canonical timestamp texts.

use crate::engine::ingest_accounting_schema::{bootstrap_needed, validate_work_row};
use persistence_kit::StorageRow;
use super::accounting_values::text;
use super::checkpoint_rows::estate_values;
use super::expectations::expect_decoding;
use super::probed_storage::with_probe;
use super::storage_fixtures::full_storage;
use super::test_constants::CHECKPOINTS;
use super::work_rows::work_row;

/// Non-canonical timestamp texts. The canonical parser refuses every form here.
const NONCANONICAL_TIMESTAMPS: [&str; 5] = [
    "2026-10-05T17:22:00.500ZXYZ",
    "2026-10-05T17:22:00.500+0200",
    "2026-10-05T17:22:00.500+02",
    "2026-10-05T17:22:00.500+24:00",
    "1500-02-29T00:00:00Z",
];

const CANONICAL_TIMESTAMP: &str = "2026-10-05T17:22:00.500Z";

#[test]
fn timestamp_text_work_rejects_noncanonical_forms() {
    for form in NONCANONICAL_TIMESTAMPS {
        expect_decoding(
            validate_work_row(&work_row(&[("original_write_instant", text(form))])),
            form,
        );
    }
    assert_eq!(
        validate_work_row(&work_row(&[(
            "original_write_instant",
            text(CANONICAL_TIMESTAMP)
        )])),
        Ok(()),
        "the canonical form passes"
    );
}

#[test]
fn timestamp_text_checkpoint_rejects_noncanonical_forms() {
    let storage = full_storage();
    let (probed, probe) = with_probe(&storage);
    for form in NONCANONICAL_TIMESTAMPS {
        let mut row = estate_values("ready", 1, 1, 1);
        row.insert("updated_at".to_string(), text(form));
        probe.serve(CHECKPOINTS, vec![StorageRow::new(row)]);
        expect_decoding(bootstrap_needed(&probed), form);
    }
    let mut canonical = estate_values("ready", 1, 1, 1);
    canonical.insert("updated_at".to_string(), text(CANONICAL_TIMESTAMP));
    probe.serve(CHECKPOINTS, vec![StorageRow::new(canonical)]);
    assert_eq!(bootstrap_needed(&probed), Ok(false), "the canonical form passes");
    probe.stop_serving();
}
