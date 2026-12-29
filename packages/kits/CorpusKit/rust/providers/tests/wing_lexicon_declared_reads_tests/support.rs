//! Shared constants and estate helpers for the declared-reads gates.

use std::sync::Arc;

use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconDocument, WingLexiconRead, WingLexiconStore};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

/// The wing whose lexicon is built. The scoped model parser requires a UUID.
pub(super) const WING: &str = "2f17c1ab-86b5-48a1-9d46-80e077660701";

/// Every write instant in these tests (epoch seconds, the store's public unit).
const NOW_SECS: i64 = 1_790_000_000;

/// The cohort revision the rebuild records.
const MEMBERSHIP: &str = "membership-1";

/// The term whose neighbours are read back.
pub(super) const TERM: &str = "anchor";

/// The payload table the store must declare on its own instance.
pub(super) const PAYLOAD_TABLE: &str = "corpus_wing_lexicon_payload";

/// The text the refusing wrapper puts in each refusal, so a red run names its cause.
pub(super) const UNDECLARED: &str = "UNDECLARED_TABLE";

// ── Estate helpers ─────────────────────────────────────────────────────────

/// A new SqliteStorage instance over `path`. Two calls with one path give two
/// instances over one database file, each with its own declaration registry.
pub(super) fn sqlite(path: &str, estate: Uuid) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        estate,
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open SQLite storage"))
}

fn doc(id: &str, text: &str) -> WingLexiconDocument {
    WingLexiconDocument {
        id: id.into(), revision: 1, digest: format!("{id}-1"), text: text.into(),
        raw_state: 0, raw_sensitivity: 0,
    }
}

/// The smallest cohort a rebuild accepts (three admitted documents).
fn cohort() -> Vec<WingLexiconDocument> {
    vec![
        doc("source-a", "anchor apple bright harbour"),
        doc("source-b", "anchor apple calm lantern"),
        doc("source-c", "anchor berry clear harbour"),
    ]
}

/// Migrate the counts and basis tables at `path`, and the payload table when
/// `with_payload`. Returns the storage instance that did it.
pub(super) fn migrated(path: &str, estate: Uuid, with_payload: bool) -> Arc<dyn Storage> {
    let storage = sqlite(path, estate);
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).expect("migrate count tables");
    storage.migrate(&BasisStore::schema_declaration()).expect("migrate basis tables");
    if with_payload {
        storage.migrate(&WingLexiconStore::payload_schema_declaration()).expect("migrate payload table");
    }
    storage
}

/// Rebuild the wing's lexicon at `path` (payload table enrolled) and return the
/// neighbours of `TERM` the writing store reads back. Its storage is dropped on return.
pub(super) fn rebuilt_estate(path: &str, estate: Uuid) -> WingLexiconRead {
    let store = WingLexiconStore::new(migrated(path, estate, true));
    let report = store
        .rebuild(WING, MEMBERSHIP, &cohort(), NOW_SECS, 10, || Ok(true))
        .expect("rebuild the wing lexicon");
    assert!(report.completed, "precondition: the rebuild completed");
    let read = store.neighbours(WING, TERM, 8).expect("neighbours on the writing store");
    assert!(!read.neighbours.is_empty(), "precondition: the rebuild wrote neighbours for {TERM}");
    read
}
