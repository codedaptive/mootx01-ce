//! Shared setup for the `kg_fact_audit_gate_tests` tests.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::row_key_derivation::deterministic_row_key;
use substrate_types::AuditEvent;
use substrate_types::LatticeAnchor;

use crate::scratch::ScratchDir;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Timestamp for store opens and mutations, in epoch milliseconds, matching the
/// production callers. The HLC treats it as an opaque i64, and no assertion here
/// depends on its unit.
pub(super) const NOW: i64 = 1_700_000_000;

/// A fact id that is NOT a valid UUID string — exercises the SHA-256 branch
/// of `deterministic_row_key`. Uuid::parse_str on this must return Err
/// (asserted in each Case 1 test body so the SHA-256 branch is visible).
pub(super) const FACT_ID_NON_UUID: &str = "fact-not-a-uuid-2";

/// The actor (changed_by) threaded through to the audit row.
pub(super) const ACTOR: &str = "kgfact-audit-gate-test";

/// The reason threaded through to the audit row.
pub(super) const REASON: &str = "gate-test-retirement";

/// UDC code for the anchored source drawer used in Cases 1 and 4.
pub(super) const DRAWER_UDC: &str = "gate-test-udc-001";

/// Wikidata QID for the anchored source drawer used in Cases 1 and 4.
pub(super) const DRAWER_QID: &str = "Q99999";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Open a fresh InMemoryDrawerStore for each test.
pub(super) fn open_inmemory() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(NOW, None).unwrap()
}

/// An SQLite path inside its own [`ScratchDir`]: the file and its `-wal` / `-shm`
/// siblings are deleted with the directory when this drops. Declare it before any
/// store opened on `path`, so that store drops first.
pub(super) struct TempDb {
    pub(super) path: String,
    pub(super) _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("kgfact-audit-gate");
        let path = scratch.file("lk_kgfact_audit_gate.db");
        TempDb { path, _scratch: scratch }
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }
}

/// Open a fresh SQLite store at `path`.
pub(super) fn open_sqlite(path: &str) -> SqliteDrawerStore {
    SqliteDrawerStore::from_path(path, NOW, None, 5.0).unwrap()
}

/// Insert an anchored source drawer (udc_code + wikidata_qid) into the store.
/// Uses the supplied id so the caller can reference it as source_drawer_id on a fact.
pub(super) fn insert_anchored_drawer(store: &dyn DrawerStore, id: &str) {
    let mut d = Drawer::new(id, "anchor drawer content", "test-parent", "gate-test", NOW - 100, "test-model-v1");
    d.udc_code = DRAWER_UDC.to_string();
    d.wikidata_qid = Some(DRAWER_QID.to_string());
    store.add_drawer(&d, NOW).unwrap();
}

/// Assert all Case 1 fields on the audit event (shared by InMemory and SQLite).
/// Caller already verified events.len() == 1.
///
/// - row_id.0 must equal the SHA-256-derived UUID for FACT_ID_NON_UUID
/// - verb must be "retract"
/// - after_lattice_anchor must equal LatticeAnchor::udc_qid(DRAWER_UDC, DRAWER_QID)
/// - after_lattice_anchor.qid_pointer != 0 (confirms udc_qid branch, not null-anchor)
/// - reason == Some(REASON)
/// - actor == ACTOR
/// - after_bitmaps.0 bits 0-5 == 18 (State::Withdrawn)
pub(super) fn assert_case1_event(event: &AuditEvent) {
    let expected_row_id = deterministic_row_key(FACT_ID_NON_UUID);
    assert_eq!(
        event.row_id.0, expected_row_id.as_u128(),
        "row_id must equal deterministic_row_key(FACT_ID_NON_UUID) — SHA-256 branch"
    );
    assert_eq!(
        event.verb, "retract",
        "verb must be 'retract' (RowVerb::Retract rawValue)"
    );
    let expected_anchor = LatticeAnchor::udc_qid(DRAWER_UDC, DRAWER_QID);
    assert_eq!(
        event.after_lattice_anchor.udc_code, expected_anchor.udc_code,
        "after_lattice_anchor.udc_code must equal udc_qid(DRAWER_UDC, DRAWER_QID).udc_code"
    );
    assert_eq!(
        event.after_lattice_anchor.qid_pointer, expected_anchor.qid_pointer,
        "after_lattice_anchor.qid_pointer must equal udc_qid anchor's qid_pointer"
    );
    assert_ne!(
        event.after_lattice_anchor.qid_pointer, 0,
        "qid_pointer must be non-zero for a drawer with a non-empty wikidata_qid — \
         confirms udc_qid branch, not null-anchor branch"
    );
    assert_eq!(
        event.reason.as_deref(),
        Some(REASON),
        "reason must be threaded through to the audit row"
    );
    assert_eq!(
        event.actor, ACTOR,
        "actor must equal the changed_by parameter"
    );
    let state_raw = event.after_bitmaps.0 & 0x3F;
    assert_eq!(
        state_raw, 18,
        "adjective bits 0-5 must equal State::Withdrawn raw value (18)"
    );
}
