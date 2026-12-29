// codechi:test rit
// marker_tests.rs: the ingest-accounting marker reader.

use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::engine::ingest_accounting_schema::{bootstrap_needed, encode_bindings};
use persistence_kit::{SchemaLedgerVersion, StorageError, StorageRow, TypedValue};
use std::collections::BTreeMap;
use super::accounting_values::{binding, empty_bindings, estate_snapshot_frame};
use super::checkpoint_rows::{checkpoint_values, estate_values, put_checkpoint, reset_checkpoints};
use super::expectations::{expect_decoding, expect_store_io};
use super::probed_storage::with_probe;
use super::storage_fixtures::{full_storage, plain_storage};
use super::test_constants::{CHECKPOINTS, MODEL_VERSION};

#[test]
fn marker_ledger_absent_and_zero_no_reads() {
    // Absent ledger: nothing is registered on this estate.
    let absent = plain_storage();
    let (absent_probed, absent_probe) = with_probe(&absent);
    assert_eq!(bootstrap_needed(&absent_probed), Ok(true), "absent ledger needs bootstrap");
    assert!(absent_probe.read_tables().is_empty(), "absent ledger: no row query");
    assert_eq!(absent_probe.transaction_count(), 0, "absent ledger: no transaction");
    assert_eq!(
        absent.table_exists(CHECKPOINTS),
        Ok(false),
        "absent ledger: the reader creates nothing"
    );

    // Version 0: the ledger exists but records no row for this kit.
    let zero = plain_storage();
    zero.migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("register another kit");
    let (zero_probed, zero_probe) = with_probe(&zero);
    assert_eq!(bootstrap_needed(&zero_probed), Ok(true), "version 0 needs bootstrap");
    assert!(zero_probe.read_tables().is_empty(), "version 0: no row query");
    assert_eq!(zero_probe.transaction_count(), 0, "version 0: no transaction");
    assert_eq!(zero.table_exists(CHECKPOINTS), Ok(false), "version 0: nothing created");
}

#[test]
fn marker_incomplete_and_ready_structural() {
    let storage = full_storage();
    assert_eq!(bootstrap_needed(&storage), Ok(true), "missing marker needs bootstrap");
    assert_eq!(
        storage.row_store().count(CHECKPOINTS, None),
        Ok(0),
        "the reader writes no marker"
    );

    for (state, bootstrap, epoch, revision) in [
        ("unbootstrapped", 0, 0, 0),
        ("building", 0, 1, 1),
        ("durable", 0, 1, 2),
        ("retired", 0, 3, 4),
    ] {
        reset_checkpoints(&storage);
        put_checkpoint(&storage, estate_values(state, bootstrap, epoch, revision));
        assert_eq!(
            bootstrap_needed(&storage),
            Ok(true),
            "estate state {state} still needs bootstrap"
        );
    }

    // Structural only: a valid ready marker is not proof of resident installation.
    reset_checkpoints(&storage);
    put_checkpoint(&storage, estate_values("ready", 1, 1, 1));
    assert_eq!(
        bootstrap_needed(&storage),
        Ok(false),
        "structurally complete ready marker (not resident proof)"
    );
}

#[test]
fn marker_corruption_and_io_propagate() {
    let storage = full_storage();
    let (probed, probe) = with_probe(&storage);

    let malformed: Vec<(&str, BTreeMap<String, TypedValue>)> = vec![
        (
            "unknown maintenance state",
            checkpoint_values(
                "estate",
                "",
                "preparing",
                0,
                1,
                1,
                0,
                empty_bindings(),
                estate_snapshot_frame(1, 1),
            ),
        ),
        ("ready without bootstrap version 1", estate_values("ready", 0, 1, 1)),
        ("building with bootstrap version 1", estate_values("building", 1, 1, 1)),
        ("ready at epoch zero", estate_values("ready", 1, 0, 1)),
        (
            "negative revision",
            checkpoint_values(
                "estate",
                "",
                "durable",
                0,
                1,
                -1,
                0,
                empty_bindings(),
                estate_snapshot_frame(1, 1),
            ),
        ),
        (
            "garbage snapshot frame",
            checkpoint_values(
                "estate",
                "",
                "ready",
                1,
                1,
                1,
                0,
                empty_bindings(),
                b"garbage".to_vec(),
            ),
        ),
        (
            "estate with non-empty bindings",
            checkpoint_values(
                "estate",
                "",
                "ready",
                1,
                1,
                1,
                0,
                encode_bindings(&[binding(MODEL_VERSION, &[1])])
                    .expect("valid bindings fixture"),
                estate_snapshot_frame(1, 1),
            ),
        ),
    ];
    for (why, values) in malformed {
        reset_checkpoints(&storage);
        put_checkpoint(&storage, values);
        expect_decoding(bootstrap_needed(&probed), why);
    }

    reset_checkpoints(&storage);
    let mut nulled = estate_values("ready", 1, 1, 1);
    nulled.insert("revision".to_string(), TypedValue::Null);
    probe.serve(CHECKPOINTS, vec![StorageRow::new(nulled)]);
    expect_decoding(bootstrap_needed(&probed), "null revision");
    probe.stop_serving();

    probe.refuse_table(Some(CHECKPOINTS));
    expect_store_io(bootstrap_needed(&probed), "refused checkpoint read");
    probe.refuse_table(None);

    probe.answer_ledger(Some(Err(StorageError::BackendUnavailable {
        reason: "ledger probe refused".to_string(),
    })));
    expect_store_io(bootstrap_needed(&probed), "ledger I/O failure");
    probe.answer_ledger(Some(Ok(SchemaLedgerVersion::Version(2))));
    assert!(
        bootstrap_needed(&probed).is_err(),
        "undeclared or unsupported ledger version propagates"
    );
    probe.answer_ledger(None);
}
