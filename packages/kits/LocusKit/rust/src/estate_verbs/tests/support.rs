// The one support file of the estate_verbs tests (small-files rule 4): every helper two or more
// suites share lives here, so it runs to 297 lines.

pub(super) use crate::adjectives::State;
pub(super) use crate::bitmap_evaluator::BitmapEvaluator;
pub(super) use crate::default_wings::DEFAULT_WING_NAME;
pub(super) use crate::drawer::Drawer;
pub(super) use crate::drawer_operational::DrawerFeatureFlags;
pub(super) use crate::error::LocusKitError;
pub(super) use crate::estate::Estate;
pub(super) use crate::estate_types::LatticeAnchor;
pub(super) use crate::frames::TunnelCaptureFrame;
pub(super) use crate::frames::{CaptureFrame, LearnFrame, MutationKind};
pub(super) use crate::provenance::Confirmation;
pub(super) use crate::filter::{HydrationLevel, RecallFrame};
pub(super) use crate::recall_trace_item::RecallTraceItem;
// `recalled_at` on recall-trace rows is TEXT, written through the public
// PersistenceKit codec (LOCUSKIT_SPEC I-7).
pub(super) use persistence_kit::timestamp::format_iso8601;
pub(super) use uuid::Uuid;
pub(super) use substrate_kernel::bit_field;
pub(super) use substrate_lib::row_state::RowVerb;
// `chest_placement` and `content_fingerprint` are used only by the chests
// tests (through `use super::support::*`); the re-bin that uses them lives in
// estate_rebin_room.rs.
#[cfg(test)]
pub(super) use engram_lib::chest_placement;
pub(super) use engram_lib::morton_key::MortonKey;
pub(super) use std::collections::{BTreeMap, HashSet};
#[cfg(test)]
pub(super) use substrate_ml::content_fingerprint;
pub(super) use crate::adjectives::Trust;
pub(super) use crate::drawer_operational::CaptureChannel;
pub(super) use crate::drawer_store_inmemory::InMemoryDrawerStore;
pub(super) use crate::estate_types::OwnerCredentials;
pub(super) use crate::filter::Filter;
pub(super) use std::sync::Arc;
pub(super) use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
pub(super) use crate::drawer_store_sqlite::SqliteDrawerStore;
pub(super) use crate::test_scratch::ScratchDir;
pub(super) use crate::estate_verbs::ChestRange;
pub(super) use crate::estate_verbs::RECALL_CANDIDATE_CAP;
pub(super) use crate::estate_verbs::audit_verbs;

/// The instant (epoch ms, 2027-01-15) the tests pass to `mutate_at`: later than every fixed
/// 1.7e12 store, capture and withdraw instant here, earlier than verb_now's 4_102_444_800_000.
pub(super) const MUTATE_NOW: i64 = 1_800_000_000_000;

pub(super) fn make_estate() -> Estate {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap());
    Estate::create(store, OwnerCredentials::new("owner"), None).unwrap()
}

pub(super) fn basic_capture(estate: &Estate, content: &str, room: &str) -> Drawer {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    // Epoch MILLISECONDS.
    estate.capture(frame, 1_700_000_001_000).unwrap()
}

/// Capture with a shared lineage so the supersession cascade fires.
pub(super) fn capture_in_lineage(estate: &Estate, content: &str, lineage: Uuid, now: i64) -> Drawer {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "r",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    frame.lineage_id = Some(lineage);
    estate.capture(frame, now).unwrap()
}

pub(super) fn state_of(estate: &Estate, id: &str) -> State {
    let d = estate.store.get_drawer(id).unwrap().unwrap();
    State::from_raw(d.adjective_bitmap & 0x3F)
}

/// One value for each adjective axis a correction sets: sensitivity (bits
/// 6 to 11), exportability (bits 12 to 17) and trust (bits 18 to 23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AxisValues {
    sensitivity: AdjectiveSensitivity,
    exportability: AdjectiveExportability,
    trust: Trust,
}

/// The values a fresh capture holds, which are the bitmap defaults: Normal
/// sensitivity, Private exportability and Verbatim trust.
pub(super) const CAPTURE_HELD: AxisValues = AxisValues {
    sensitivity: AdjectiveSensitivity::Normal,
    exportability: AdjectiveExportability::Private,
    trust: Trust::Verbatim,
};

/// A different value on every axis, for a drawer that holds `CAPTURE_HELD`.
pub(super) const CAPTURE_ANOTHER: AxisValues = AxisValues {
    sensitivity: AdjectiveSensitivity::Elevated,
    exportability: AdjectiveExportability::Public,
    trust: Trust::Derived,
};

/// The values an accepted drawer holds. S-1 needs trust raw 3 to 5, and Accept
/// is reached with Canonical (raw 3). S-4 caps sensitivity at Elevated, and the
/// held sensitivity is the default Normal.
pub(super) const ACCEPTED_HELD: AxisValues = AxisValues {
    sensitivity: AdjectiveSensitivity::Normal,
    exportability: AdjectiveExportability::Private,
    trust: Trust::Canonical,
};

/// A different value on every axis, for an accepted drawer. Derived trust
/// passes S-1 and Elevated sensitivity passes S-4, so neither invariant can be
/// what refuses the call.
pub(super) const ACCEPTED_ANOTHER: AxisValues = AxisValues {
    sensitivity: AdjectiveSensitivity::Elevated,
    exportability: AdjectiveExportability::Public,
    trust: Trust::Derived,
};

/// The three adjective axes of a drawer, decoded from its adjective bitmap.
pub(super) fn axis_values_of(estate: &Estate, id: &str) -> AxisValues {
    use substrate_kernel::bit_field;
    let d = estate.store.get_drawer(id).unwrap().unwrap();
    AxisValues {
        sensitivity: AdjectiveSensitivity::from_raw(bit_field::extract_field(d.adjective_bitmap, 6, 6)),
        exportability: AdjectiveExportability::from_raw(bit_field::extract_field(d.adjective_bitmap, 12, 6)),
        trust: Trust::from_raw(bit_field::extract_field(d.adjective_bitmap, 18, 6)),
    }
}

/// What a refused correction must leave unchanged: the drawer's three bitmaps
/// and its audit-row count.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct CorrectionSnapshot {
    adjective: i64,
    operational: i64,
    provenance: i64,
    audit_rows: usize,
}

pub(super) fn correction_snapshot(estate: &Estate, id: &str) -> CorrectionSnapshot {
    let d = estate.store.get_drawer(id).unwrap().unwrap();
    CorrectionSnapshot {
        adjective: d.adjective_bitmap,
        operational: d.operational_bitmap,
        provenance: d.provenance,
        audit_rows: estate.store.audit_events_for_row(id).unwrap().len(),
    }
}

/// Runs one correction against a drawer in `state` and checks the refusal: the
/// exact error, then a snapshot that has not moved.
pub(super) fn assert_correction_refused(
    estate: &Estate,
    id: &str,
    state: State,
    label: &str,
    correction: MutationKind,
) {
    let before = correction_snapshot(estate, id);
    let expected = LocusKitError::DisciplineViolation {
        from: state.raw_value(),
        to: state.raw_value(),
        reason: "adjective correction refused: the drawer is not active".to_string(),
    };
    match estate.mutate_at(id, correction, None, MUTATE_NOW) {
        Err(err) => assert_eq!(err, expected, "{label} correction on a {state:?} drawer"),
        Ok(()) => panic!("{label} correction on a {state:?} drawer was admitted; it must be refused"),
    }
    assert_eq!(
        correction_snapshot(estate, id),
        before,
        "{label} correction on a {state:?} drawer must write nothing"
    );
}

/// Runs the sensitivity, exportability and trust corrections in turn, each to
/// its value in `to`, against a drawer in `state`.
pub(super) fn assert_all_corrections_refused(estate: &Estate, id: &str, state: State, to: AxisValues) {
    assert_correction_refused(estate, id, state, "sensitivity", MutationKind::CorrectSensitivity(to.sensitivity));
    assert_correction_refused(estate, id, state, "exportability", MutationKind::CorrectExportability(to.exportability));
    assert_correction_refused(estate, id, state, "trust", MutationKind::CorrectTrust(to.trust));
}

/// A Pending drawer, inserted with state raw 1 through `add_drawer`. The capture
/// gate admits Pending as an initial state, while the transition validator
/// refuses Active to Pending, so no verb reaches Pending from a captured drawer.
/// The other axes keep the capture defaults.
pub(super) fn pending_drawer(estate: &Estate) -> String {
    let room = basic_capture(estate, "pending room anchor", "study");
    let mut drawer = Drawer::new(
        Uuid::new_v4().to_string(),
        "pending drawer",
        room.parent_node_id.clone(),
        "alice",
        1_700_000_001_000,
        "test-v1",
    );
    drawer.adjective_bitmap = State::Pending.raw_value();
    estate.store.add_drawer(&drawer, 1_700_000_001_000).unwrap();
    drawer.id
}

/// A Contested drawer, reached through the Contest verb from Active.
pub(super) fn contested_drawer(estate: &Estate) -> String {
    let drawer = basic_capture(estate, "contested target", "study");
    estate.mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW).unwrap();
    drawer.id
}

/// An Accepted drawer, reached as the accept tests reach it: trust lifted to
/// Canonical, then Accept.
pub(super) fn accepted_drawer(estate: &Estate) -> String {
    let drawer = basic_capture(estate, "accepted target", "study");
    estate.mutate_at(&drawer.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    estate.mutate_at(&drawer.id, MutationKind::Accept, None, MUTATE_NOW).unwrap();
    drawer.id
}

/// A SQLite estate file inside its own scratch directory. Dropping the guard
/// removes that directory with the `-wal` and `-shm` siblings. Bind a
/// `TempDb` before any estate opened on its path: locals drop in reverse
/// order, so the estate's connection closes before the directory goes.
pub(super) struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("recall-test");
        let path = scratch.file("estate.db");
        TempDb { path, _scratch: scratch }
    }
}

/// A SQLite-backed estate at the path `db` owns. `db` must outlive the
/// returned estate, so the calling test binds it first.
pub(super) fn make_sqlite_estate(db: &TempDb) -> Estate {
    let store = Arc::new(SqliteDrawerStore::from_path(&db.path, 1_700_000_000, None, 5.0).unwrap());
    Estate::create(store, OwnerCredentials::new("owner"), None).unwrap()
}

/// Capture `n` drawers into `estate`, content "doc-i" in room "den".
pub(super) fn capture_n(estate: &Estate, n: usize) {
    for i in 0..n {
        let frame = CaptureFrame::new(
            format!("doc-{i}"),
            CaptureChannel::Typed,
            "den",
            LatticeAnchor::udc("5"),
            "alice",
            "test-v1",
        );
        // Stagger the capture time (filed_at, and event_time with it) so the
        // bounded scan has a deterministic order.
        estate.capture(frame, 1_700_000_001 + i as i64).unwrap();
    }
}

/// Seed `n` drawers with content "doc-i" in room "den" in one batch.
/// Per-frame filed_at and event_time stamps match `capture_n`, preserving
/// distinct timestamps for the recall scan's (eventTime, content, id) order.
pub(super) fn capture_batch_n(estate: &Estate, n: usize) {
    let frames = (0..n)
        .map(|i| {
            let mut frame = CaptureFrame::new(
                format!("doc-{i}"),
                CaptureChannel::Typed,
                "den",
                LatticeAnchor::udc("5"),
                "alice",
                "test-v1",
            );
            frame.capture_date = Some(1_700_000_001 + i as i64);
            frame.event_time = Some(1_700_000_001 + i as i64);
            frame
        })
        .collect();
    estate
        .capture_batch(frames, 1_700_000_001 + (n - 1) as i64)
        .unwrap();
}

pub(super) fn unconfirmed_frame() -> RecallFrame {
    RecallFrame::new(vec![Filter::CurrentlyBelieve, Filter::Unconfirmed])
}
