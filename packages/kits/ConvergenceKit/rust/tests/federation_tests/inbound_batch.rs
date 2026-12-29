// codechi:test rit
use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Column, Storage, StoragePredicate, TypedValue};
use substrate_types::hlc::HLC;
use convergence_kit::{
    envelope_signing_bytes, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec,
    LocalIdentity, PackedHLC, PayloadKind, Relay, SignedEnvelope, SyncEngine, SyncEventKind,
    SyncRecord, SyncState,
};
use uuid::Uuid;

use super::support::{make_storage, sample_manifest};

// ── A refused batch counts once; one `now` per pull ──────

/// 2^53 + 1 as a JSON number: one past the closed timestamp bound of ±2^53, so
/// `SyncValueBox` refuses it at decode. The decode vectors are in
/// `json_conformance_tests/timestamp_decode.rs`.
const REFUSED_TIMESTAMP: u64 = 9_007_199_254_740_993;

/// Builds an envelope from `signer` over `payload`, using the canonical signing
/// bytes the engine rebuilds and verifies (`envelope_signing_bytes`).
fn signed_batch_envelope(signer: &LocalIdentity, payload: Vec<u8>) -> SignedEnvelope {
    let hlc = PackedHLC { physical_time: 1000, logical_count: 1, node_id: 0 };
    let pk = signer.public_key_bytes();
    let signing_bytes = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, &payload, &hlc);
    SignedEnvelope {
        sender_public_key: pk,
        payload_kind: PayloadKind::SyncRecordBatch,
        payload,
        signature: signer.sign(&signing_bytes),
        hlc,
    }
}

/// A one-record batch: a valid `drawers` insert except that its `at` column
/// carries the refused timestamp.
fn refused_timestamp_batch() -> Vec<u8> {
    let batch = serde_json::json!([{
        "table": "drawers",
        "event": "insert",
        "rowKey": Uuid::new_v4().to_string(),
        "values": { "entries": { "at": { "kind": "timestamp", "payload": REFUSED_TIMESTAMP } } },
        "hlc": { "physicalTime": 1000, "logicalCount": 1, "nodeID": 0 },
        "schemaVersion": 1,
        "kitID": "test-kit"
    }]);
    serde_json::to_vec(&batch).unwrap()
}

/// A one-record batch of a valid `drawers` insert for `row_key` at `schema_version`.
fn drawers_batch(row_key: Uuid, schema_version: i32) -> Vec<u8> {
    let record = SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        row_key,
        None,
        HLC { physical_time: 1, logical_count: 0, node_id: 1 },
        schema_version,
        "test-kit",
    );
    serde_json::to_vec(&vec![record]).unwrap()
}

/// Renders epoch seconds as `YYYY-MM-DDTHH:MM:SSZ`, the form `received_at` is
/// stored in. Howard Hinnant's civil-from-days, written out here rather than
/// reused from the crate, so the check does not share the code it checks.
fn iso8601_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, rem / 3_600, (rem % 3_600) / 60, rem % 60
    )
}

/// A batch the decoder refuses is one conflict for its envelope, and
/// the pull goes on to the next envelope. Mutation check: dropping the
/// `conflicts += 1` in the batch-decode failure arm of `pull` (rust/src/federation/federation_sync_engine_sync_engine.rs)
/// must turn this test red.
#[test]
fn undecodable_envelope_counts_one_conflict_and_next_is_applied() {
    let relay = Arc::new(FederationRelay::new());
    let id_victim = Arc::new(LocalIdentity::generate());
    let id_trusted = Arc::new(LocalIdentity::generate());
    let mut victim = FederationSyncEngine::new(id_victim, relay.clone());
    let mut trusted = FederationSyncEngine::new(id_trusted.clone(), relay.clone());
    let victim_storage = make_storage();
    victim.enable(sample_manifest(), victim_storage.clone()).unwrap();
    trusted.enable(sample_manifest(), make_storage()).unwrap();
    // The sender is a registered peer, so the envelope passes the pairing and
    // signature checks and reaches the batch decode.
    let family = HyperplaneFamilySpec::new(0x5EED_0462);
    victim.pair(&trusted, family.clone()).unwrap();
    trusted.pair(&victim, family).unwrap();

    // Precondition: the refusal is the timestamp range check, not another malformed
    // field, so the test reaches the arm it is named for.
    let refused = refused_timestamp_batch();
    let decode_err = serde_json::from_slice::<Vec<SyncRecord>>(&refused)
        .expect_err("a timestamp of 2^53 + 1 must be refused at decode");
    assert!(
        decode_err.to_string().contains("timestamp seconds out of range"),
        "refused for the wrong reason: {decode_err}"
    );

    let good_id = Uuid::new_v4();
    let sentinel = convergence_kit::PeerIdentity::new([0u8; 32]);
    relay.broadcast(&sentinel, signed_batch_envelope(&id_trusted, refused));
    relay.broadcast(&sentinel, signed_batch_envelope(&id_trusted, drawers_batch(good_id, 1)));

    let receipt = victim.pull().unwrap();
    assert_eq!(receipt.conflicts, 1, "the refused batch counts as one conflict");
    assert_eq!(receipt.pulled, 1, "the batch after it must still apply");
    let good_row = victim_storage.row_store().query(
        "drawers",
        Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Uuid(good_id))),
        &[],
        None,
        None,
    ).unwrap();
    assert_eq!(good_row.len(), 1, "the good row must be present");
}

/// A pull reads the clock once. A future-schema record that the
/// pull holds is stamped with the same instant as the receipt that pull returns,
/// and the engine's last-pull instant (`SyncState::Enabled.last_pull_secs`) is
/// that instant too.
#[test]
fn pull_stamps_one_clock_read_on_hold_receipt_and_last_pull() {
    let relay = Arc::new(FederationRelay::new());
    let id_victim = Arc::new(LocalIdentity::generate());
    let id_trusted = Arc::new(LocalIdentity::generate());
    let mut victim = FederationSyncEngine::new(id_victim, relay.clone());
    let mut trusted = FederationSyncEngine::new(id_trusted.clone(), relay.clone());
    let victim_storage = make_storage();
    victim.enable(sample_manifest(), victim_storage.clone()).unwrap();
    trusted.enable(sample_manifest(), make_storage()).unwrap();
    let family = HyperplaneFamilySpec::new(0x5EED_0461);
    victim.pair(&trusted, family.clone()).unwrap();
    trusted.pair(&victim, family).unwrap();

    // Schema 2 against the victim's schema 1: the record is held, not applied.
    let sentinel = convergence_kit::PeerIdentity::new([0u8; 32]);
    relay.broadcast(&sentinel, signed_batch_envelope(&id_trusted, drawers_batch(Uuid::new_v4(), 2)));

    let receipt = victim.pull().unwrap();
    assert_eq!(receipt.pulled, 0);
    assert_eq!(receipt.conflicts, 0, "a held future-schema record is not a conflict");
    // The hold queue's table name, as FED_PENDING_SKEW_TABLE (rust/src/federation/fed_tables.rs) spells it.
    let held = victim_storage.row_store().query("_fed_pending_skew", None, &[], None, None).unwrap();
    assert_eq!(held.len(), 1, "one record must be held");
    let received_at = match held[0].get("received_at") {
        Some(TypedValue::Text(text)) => text.clone(),
        other => panic!("received_at must be TEXT, got {other:?}"),
    };
    assert_eq!(
        received_at,
        iso8601_utc(receipt.timestamp_secs),
        "the held record and the receipt must carry the same pull instant"
    );
    match victim.state() {
        SyncState::Enabled { last_pull_secs, .. } => assert_eq!(
            last_pull_secs,
            Some(receipt.timestamp_secs),
            "the engine's last pull must be the pull's own clock read"
        ),
        other => panic!("expected an enabled engine, got {other:?}"),
    }
}

// ── Inexact timestamp on the inbound pull (SPEC B-5) ────────────────────

/// A `drawers` table that declares the `at` Timestamp column the test record
/// carries. The pull writes the record as sent, so an applied row would hold a
/// Timestamp in `at`. `make_storage` declares only `id`.
fn make_storage_with_timestamp_column() -> Arc<dyn Storage> {
    use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("at", ColumnType::Timestamp),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open drawers schema with an at column");
    storage
}

/// A signed envelope whose one record carries `at` = 4503599627370497.5 as hand-written
/// JSON number text. That is 2^52 + 1.5, which is not a whole number of seconds.
/// Read as a float it becomes 4503599627370498, so a decode that goes through f64
/// would apply the row.
///
/// Expected: the envelope is refused at decode, so the pull counts one conflict
/// and applies nothing.
#[test]
fn inbound_envelope_refuses_inexact_timestamp() {
    let relay = Arc::new(FederationRelay::new());
    let id_victim = Arc::new(LocalIdentity::generate());
    let id_trusted = Arc::new(LocalIdentity::generate());
    let mut victim = FederationSyncEngine::new(id_victim, relay.clone());
    let mut trusted = FederationSyncEngine::new(id_trusted.clone(), relay.clone());
    let victim_storage = make_storage_with_timestamp_column();
    victim.enable(sample_manifest(), victim_storage.clone()).unwrap();
    trusted.enable(sample_manifest(), make_storage()).unwrap();
    let family = HyperplaneFamilySpec::new(0x5EED_0A73);
    victim.pair(&trusted, family.clone()).unwrap();
    trusted.pair(&victim, family).unwrap();

    let row_key = Uuid::new_v4();
    let batch = r#"[{"table":"drawers","event":"insert","rowKey":"ROW_KEY","values":{"entries":{"at":{"kind":"timestamp","payload":4503599627370497.5}}},"hlc":{"physicalTime":1000,"logicalCount":1,"nodeID":0},"schemaVersion":1,"kitID":"test-kit"}]"#
        .replace("ROW_KEY", &row_key.to_string())
        .into_bytes();

    let sentinel = convergence_kit::PeerIdentity::new([0u8; 32]);
    relay.broadcast(&sentinel, signed_batch_envelope(&id_trusted, batch.clone()));

    let receipt = victim.pull().unwrap();
    assert_eq!(receipt.conflicts, 1, "the envelope with the inexact timestamp counts as one conflict");
    assert_eq!(receipt.pulled, 0, "no record of the refused envelope may be applied");
    let rows = victim_storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert!(
        rows.is_empty(),
        "no row may be written for the inexact timestamp, found {} row(s)",
        rows.len()
    );

    // The refusal reason is the exact-text rule, not another malformed field.
    let decode_err = serde_json::from_slice::<Vec<SyncRecord>>(&batch)
        .expect_err("payload 4503599627370497.5 must be refused at decode");
    assert!(
        decode_err.to_string().contains("timestamp seconds must be an integer"),
        "refused for the wrong reason: {decode_err}"
    );
}
