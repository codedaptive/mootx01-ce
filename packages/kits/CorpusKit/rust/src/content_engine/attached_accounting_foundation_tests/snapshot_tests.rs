// codechi:test zit
// snapshot_tests.rs: the accounting snapshot reader.

use crate::engine::ingest_accounting_schema::{
    encode_bindings, encode_snapshot, read_checkpoint, read_snapshot, CorpusAccountingSnapshot,
};
use super::accounting_values::{binding, empty_bindings, snapshot, token};
use super::checkpoint_rows::{
    checkpoint_values, estate_values, model_values, put_checkpoint, reset_checkpoints,
};
use super::expectations::{expect_decoding, expect_guard};
use super::storage_fixtures::{full_storage, in_transaction};
use super::test_constants::{BLOB_MODEL, MODEL_VERSION, SPLIT_MODEL};
use super::work_rows::put_work;

#[test]
fn snapshot_inventory_retains_retired_resources() {
    let storage = full_storage();
    // Historical stored blobs disagree with the live rows. The reader must answer from the rows.
    let stale_estate = encode_snapshot(&CorpusAccountingSnapshot {
        estate_epoch: 9,
        estate_revision: 9,
        resources: Vec::new(),
    })
    .expect("valid stale estate fixture");
    put_checkpoint(
        &storage,
        checkpoint_values("estate", "", "ready", 1, 1, 2, 0, empty_bindings(), stale_estate),
    );
    put_checkpoint(
        &storage,
        model_values(BLOB_MODEL, "durable", 0, 2, 1, &[binding(MODEL_VERSION, &[3])]),
    );
    let historical_model = encode_snapshot(&snapshot(vec![token(
        SPLIT_MODEL,
        7,
        7,
        Vec::new(),
    )]))
    .expect("valid historical model fixture");
    put_checkpoint(
        &storage,
        checkpoint_values(
            "model",
            SPLIT_MODEL,
            "retired",
            0,
            3,
            4,
            0,
            encode_bindings(&[binding(MODEL_VERSION, &[1, 2])])
                .expect("valid historical bindings fixture"),
            historical_model,
        ),
    );

    let expected = snapshot(vec![
        token(BLOB_MODEL, 2, 1, vec![binding(MODEL_VERSION, &[3])]),
        token(SPLIT_MODEL, 3, 4, vec![binding(MODEL_VERSION, &[1, 2])]),
    ]);
    assert_eq!(in_transaction(&storage, read_snapshot), Ok(expected));
    assert_eq!(
        in_transaction(&storage, |rows| read_checkpoint("model", SPLIT_MODEL, rows))
            .map(|row| row.is_some()),
        Ok(true),
        "the retired model row is present"
    );
}

#[test]
fn snapshot_missing_or_unbootstrapped_authority() {
    let storage = full_storage();

    expect_guard(in_transaction(&storage, read_snapshot), "missing estate");
    assert_eq!(
        in_transaction(&storage, |rows| read_checkpoint("estate", "", rows))
            .map(|row| row.is_none()),
        Ok(true),
        "a missing estate is not reseeded"
    );

    put_checkpoint(&storage, estate_values("unbootstrapped", 0, 0, 0));
    expect_guard(in_transaction(&storage, read_snapshot), "unbootstrapped estate");

    reset_checkpoints(&storage);
    put_checkpoint(&storage, estate_values("ready", 1, 1, 1));
    put_checkpoint(&storage, model_values(SPLIT_MODEL, "unbootstrapped", 0, 0, 0, &[]));
    expect_guard(in_transaction(&storage, read_snapshot), "unbootstrapped model");

    reset_checkpoints(&storage);
    put_checkpoint(
        &storage,
        model_values(SPLIT_MODEL, "durable", 0, 1, 1, &[binding(MODEL_VERSION, &[1])]),
    );
    expect_decoding(
        in_transaction(&storage, read_snapshot),
        "orphaned model row without an estate",
    );

    reset_checkpoints(&storage);
    put_work(&storage);
    expect_decoding(
        in_transaction(&storage, read_snapshot),
        "orphaned work row without an estate",
    );

    reset_checkpoints(&storage);
    put_checkpoint(&storage, estate_values("ready", 1, 1, 1));
    put_checkpoint(
        &storage,
        checkpoint_values(
            "model",
            SPLIT_MODEL,
            "durable",
            0,
            1,
            1,
            5,
            empty_bindings(),
            encode_snapshot(&snapshot(vec![token(SPLIT_MODEL, 1, 1, Vec::new())]))
                .expect("valid model snapshot fixture"),
        ),
    );
    expect_decoding(
        in_transaction(&storage, read_snapshot),
        "model row with a nonzero last admission sequence",
    );
}
