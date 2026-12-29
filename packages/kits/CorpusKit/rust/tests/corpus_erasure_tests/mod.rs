// Corpus erasure tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup corpus_erasure_tests's child test modules share; one file keeps the helpers they share.
//! The corpus erasure fact (S-211, S-217, S-218): an expunge on one device writes a
//! `corpus_erasures` row that replicates as its own record, and the inbound seam
//! (`CorpusInboundSyncStorage`) scrubs every chunk the record covers, wherever and whenever
//! that chunk arrives.
//!
//! Gates for CORPUSKIT_SPEC § 13 cover immutable fact folding, clock floors, bounded
//! scrubbing, transaction rollback, canonical UUID keys, operational read failures,
//! caller-independent conflict targets, ASCII-case table names and exact-key outbox
//! retirement, plus vectors V1-V3. The manifest gate is in `hybrid_recall_tests.rs`;
//! the unseeded clock-floor gate is in `estate_clock_tests/`.
//!
//! The test composer stands in for a sync engine. Devices A, B and C are each a standalone
//! `Corpus` on their own SQLite estate; the M2 gates also run each device on the InMemory
//! backend. Delivery to a device is
//! `CorpusInboundSyncStorage::new(storage).row_store().upsert_sync(table, values, ["id"])`,
//! the call every appendOnly engine makes today, and `insert_sync` where a test names it. A
//! delivery onto a held key must return normally (`deliver_upsert`, `deliver_insert`); a gate
//! that expects a refusal makes the call itself and asserts the error.
//! What is delivered is what an engine ships:
//! - a chunk is A's full row read BEFORE A's expunge (text included);
//! - A's local scrub is an `{id}`-only upsert per scrubbed chunk;
//! - the erasure is A's `corpus_erasures` row read after the expunge.
//!
//! A's scrubbed chunk rows are never copied into another device: that would pass without
//! the seam for the wrong reason. C-origin chunks are built by hand with an explicit stamp
//! below or above the erasure stamp read from the receiving device.
//!
//! Every instant sits below 2^40 ms, so the packed `hlc` column holds the whole physical
//! time. Each test that ingests holds `shared_lock()`: ingest emits corpuskit.ingest.* metrics
//! that the telemetry tests, which hold the lock exclusively, read through a capturing sink.

use corpus_kit::{erasure_uuid, Corpus, CorpusErasureStore, CorpusInboundSyncStorage, EmbeddingModelConfig};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, Column, EstateConfiguration, IsolationLevel, OrderClause,
    RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage,
    Storage, StorageError, StorageObserver, StoragePredicate, StorageResult, StorageRow, StorageTransaction,
    TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::serial::shared_lock;

/// The source every erasure test expunges. V1 fixes its erasure key.
const SOURCE_S: &str = "source-S";
/// A source that is never expunged (G7).
const SOURCE_T: &str = "source-T";

/// The ingest instant of every first ingest.
const T_INGEST: i64 = 1_000_000;
/// The expunge instant; later than `T_INGEST`, so the chunk clock mints at this physical time.
const T_EXPUNGE: i64 = 2_000_000;
/// The re-ingest instant after an erasure (G5).
const T_REINGEST: i64 = 3_000_000;

// ── Composer: devices, storage, delivery ────────────────────────────────────

/// A per-test scratch directory, removed when the test ends, pass or fail.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A fresh directory under the system temp dir; the UUID keeps parallel tests apart.
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-erasure-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create scratch directory");
        ScratchDir(dir)
    }

    /// The estate database file inside the directory.
    fn database(&self) -> PathBuf {
        self.0.join("estate.sqlite3")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new SQLite storage instance over the estate file in `scratch`. Each estate id is fresh,
/// so two devices draw from different chunk-clock nodes.
fn open_estate(scratch: &ScratchDir) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.database().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite estate"))
}

/// Text that chunks into several chunks at the default 800-character window. `seed` makes
/// the words distinct per call, so a second ingest of the same source writes new chunk ids.
fn multi_chunk_text(seed: &str) -> String {
    (0..60).map(|i| format!("{seed}alpha{i} {seed}bravo{i} {seed}charlie{i}.")).collect::<Vec<_>>().join(" ")
}

/// The full-width stamp of a chunk or erasure row.
fn row_stamp(row: &BTreeMap<String, TypedValue>) -> HLC {
    let int = |column: &str| match row.get(column) {
        Some(TypedValue::Int(v)) => *v,
        other => panic!("{column} is not an Int: {other:?}"),
    };
    HLC {
        physical_time: int("physical_time"),
        logical_count: i32::try_from(int("logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(int("node_id")).expect("node_id fits i32"),
    }
}

/// The row's `id` column.
fn row_id(row: &BTreeMap<String, TypedValue>) -> Uuid {
    match row.get("id") {
        Some(TypedValue::Uuid(u)) => *u,
        Some(TypedValue::Text(s)) => Uuid::parse_str(s).expect("id parses as UUID"),
        other => panic!("id is not a UUID: {other:?}"),
    }
}

/// The row's `text` column.
fn row_text(row: &BTreeMap<String, TypedValue>) -> String {
    match row.get("text") {
        Some(TypedValue::Text(t)) => t.clone(),
        other => panic!("text is not Text: {other:?}"),
    }
}

/// True when a column is absent or SQL NULL.
fn is_null(value: Option<&TypedValue>) -> bool {
    matches!(value, None | Some(TypedValue::Null))
}

/// A C-origin full chunk row for `source_id` at `stamp`, with a 32-byte content hash. The
/// packed `hlc` and the three full-width columns carry the same stamp.
fn c_origin_chunk(source_id: &str, text: &str, stamp: HLC) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("source_id".to_string(), TypedValue::Text(source_id.into())),
        ("start_offset".to_string(), TypedValue::Int(0)),
        ("length".to_string(), TypedValue::Int(text.len() as i64)),
        ("text".to_string(), TypedValue::Text(text.into())),
        ("hlc".to_string(), TypedValue::Hlc(stamp)),
        ("physical_time".to_string(), TypedValue::Int(stamp.physical_time)),
        ("logical_count".to_string(), TypedValue::Int(i64::from(stamp.logical_count))),
        ("node_id".to_string(), TypedValue::Int(i64::from(stamp.node_id))),
        ("metadata".to_string(), TypedValue::Json(b"{}".to_vec())),
        ("created_at".to_string(), TypedValue::Timestamp(T_INGEST)),
        ("content_hash".to_string(), TypedValue::Blob(vec![0x5A; 32])),
    ])
}

/// A C-origin `corpus_erasures` row for `source_id` at `stamp`.
fn c_origin_erasure(source_id: &str, stamp: HLC) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(erasure_uuid(source_id, stamp))),
        ("source_id".to_string(), TypedValue::Text(source_id.into())),
        ("physical_time".to_string(), TypedValue::Int(stamp.physical_time)),
        ("logical_count".to_string(), TypedValue::Int(i64::from(stamp.logical_count))),
        ("node_id".to_string(), TypedValue::Int(i64::from(stamp.node_id))),
    ])
}

/// Build an HLC from its three parts.
fn hlc(physical_time: i64, logical_count: i32, node_id: i32) -> HLC {
    HLC { physical_time, logical_count, node_id }
}

/// Assert every row in `rows` is scrubbed: `text == ""` and `content_hash` NULL.
fn assert_scrubbed(rows: &[BTreeMap<String, TypedValue>], context: &str) {
    assert!(!rows.is_empty(), "{context}: no chunk rows to check");
    for row in rows {
        assert_eq!(row_text(row), "", "{context}: chunk {} keeps its text", row_id(row));
        assert!(is_null(row.get("content_hash")), "{context}: chunk {} keeps its content_hash", row_id(row));
    }
}

/// Assert a source's root is gone: no `corpus_metadata` row, or a NULL `merkle_root`.
fn assert_root_null(device: &Device, source_id: &str, context: &str) {
    let root = device.merkle_root(source_id);
    assert!(is_null(root.as_ref()), "{context}: merkle_root for {source_id} is {root:?}, expected NULL");
}

/// A: ingest S, read S's full rows (what the engine ships before the expunge), expunge S.
/// Returns A and the pre-expunge rows.
fn a_ingests_and_expunges(tag: &str) -> (Device, Vec<BTreeMap<String, TypedValue>>) {
    let a = Device::open(tag);
    a.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("A ingests S");
    let shipped = a.chunk_rows(SOURCE_S);
    assert!(shipped.len() >= 2, "S must chunk into several chunks, got {}", shipped.len());
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    (a, shipped)
}

/// The first key of the § 11 K1 gates. Its hex letters make a mixed-case spelling that is
/// neither the upper- nor the lower-case text; each gate adds a small offset per chunk.
const K1_BASE: u128 = 0xABCD_EF01_2345_4BCD_8EF0_ABCD_EF00_0000;

/// `id` spelled as `spelling` (one of `SPELLINGS`). The mixed spelling alternates the case of
/// the hex letters, starting upper.
fn spelled(id: Uuid, spelling: &str) -> TypedValue {
    let text = id.hyphenated().to_string();
    match spelling {
        "typed" => TypedValue::Uuid(id),
        "upper" => TypedValue::Text(text.to_uppercase()),
        "lower" => TypedValue::Text(text.to_lowercase()),
        "mixed" => {
            let mut upper = false;
            let mixed: String = text
                .chars()
                .map(|c| {
                    if !c.is_ascii_alphabetic() {
                        return c;
                    }
                    upper = !upper;
                    if upper { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }
                })
                .collect();
            assert!(mixed != text.to_uppercase() && mixed != text.to_lowercase(), "{mixed} is not mixed case");
            TypedValue::Text(mixed)
        }
        other => panic!("unknown spelling {other}"),
    }
}

/// The number of `table` rows whose stored `id` text is not the upper-case canonical form,
/// read through a raw SQLite connection. The SQLite backend stores a typed UUID as its
/// upper-case text, so any other stored text is a received spelling written as sent.
fn ids_not_typed(device: &Device, table: &str) -> i64 {
    let raw = persistence_kit::sqlite_open_v2(&device.sqlite_scratch().database(), rusqlite::OpenFlags::default())
        .expect("raw SQLite connection")
        .expect("open raw connection");
    raw.query_row(&format!("SELECT COUNT(*) FROM {table} WHERE id <> upper(id)"), [], |row| row.get(0))
        .expect("count ids by stored spelling")
}

/// One sync-tagged write of `values` into `table` through `device`'s seam: `upsert_sync` on the
/// `id` conflict column for `"upsert"`, `insert_sync` for `"insert"`. The result is returned
/// for the caller to judge.
fn t1_write(
    device: &Device,
    table: &str,
    values: BTreeMap<String, TypedValue>,
    write: &str,
) -> persistence_kit::StorageResult<persistence_kit::RowHandle> {
    let seam = device.seam();
    match write {
        "upsert" => seam.row_store().upsert_sync(table, values, &["id".to_string()]),
        "insert" => seam.row_store().insert_sync(table, values),
        other => panic!("unknown write {other}"),
    }
}

mod device;
use device::*;
mod erasure_fixtures;
use erasure_fixtures::*;

mod keys_and_coverage;
mod two_device_scrub;
mod reingest_and_clock;
mod local_expunge;
mod key_spelling;
mod redelivery_and_conflicts;
mod table_name_guards;
mod outbox_and_profile;
mod stored_erasure_validation;
mod stored_erasure_race;
