//! Fixtures shared by the R-128 read-up reader tests: the tier table and `tier_up`, the in-memory
//! estate, the raw row writes and reads, the tunnel builder, and the expunge outcome view.
//! Over 150 lines: the folder's one support file; most helpers in it are used by two or more test files.

use std::collections::BTreeMap;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::adjectives::State;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::frames::CaptureFrame;
use locus_kit::tunnel::Tunnel;
use persistence_kit::*;

pub(super) const NOW: i64 = 1_790_000_000_000;

/// Every raw a 6-bit field holds. Each vector sweeps all of them.
pub(super) const RAW_RANGE: std::ops::RangeInclusive<i64> = 0..=63;

/// The four declared sensitivity tiers, in ascending order of restriction.
pub(super) const TIERS: [(&str, i64); 4] = [("normal", 0), ("elevated", 16), ("restricted", 32), ("secret", 48)];

/// The tier the read-up decode places a sensitivity raw in, written out from
/// LOCUSKIT_SPEC § 5 B-8c, The per-axis read-up rule: 0 is normal, 1-16 elevated, 17-32 restricted, 33-63 secret.
pub(super) fn tier_up(raw: i64) -> i64 {
    match raw {
        0 => 0,
        1..=16 => 16,
        17..=32 => 32,
        _ => 48,
    }
}

/// An in-memory estate and the storage the fixtures write through. The fixtures
/// write past the seam to the same storage the estate reads.
pub(super) struct Fixture {
    pub(super) estate: Estate,
    pub(super) storage: Arc<dyn Storage>,
}

pub(super) fn fixture(owner: &str) -> Fixture {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("drawer store"));
    let storage = store.storage().expect("storage");
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new(owner), None).expect("estate");
    Fixture { estate, storage }
}

/// Captures one drawer with unique `content` at time `at` and returns its id.
pub(super) fn capture(f: &Fixture, content: &str, at: i64) -> String {
    f.estate
        .capture(
            CaptureFrame::new(content, CaptureChannel::Typed, "r128", LatticeAnchor::udc("004"), "test-agent", "test-v1"),
            at,
        )
        .expect("capture")
        .id
}

/// Overwrites one integer column of one stored row through the row store. The
/// fixtures write past the seam on purpose: the stored row is the one a corrupt
/// or foreign write would leave behind.
pub(super) fn write_bitmap(storage: &dyn Storage, table: &str, id: &str, column: &str, value: i64) {
    storage
        .row_store()
        .update(
            table,
            BTreeMap::from([(column.to_string(), TypedValue::Bitmap(value))]),
            &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update row bitmap");
}

/// Reads one integer column of one stored row. Panics when the row is missing,
/// so a check never passes on an absent row.
pub(super) fn stored_bitmap(storage: &dyn Storage, table: &str, id: &str, column: &str) -> i64 {
    let rows = storage
        .row_store()
        .query(
            table,
            Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .expect("query row");
    let row = rows.first().unwrap_or_else(|| panic!("{table} row {id} is missing"));
    match row.get(column) {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v,
        other => panic!("{table}.{column} of {id} should be an integer, got {other:?}"),
    }
}

/// Sets a drawer's whole adjective bitmap to `raw` bits 0-5 state, bits 6-11
/// sensitivity `sensitivity`, trust and the rest 0.
pub(super) fn set_access(f: &Fixture, id: &str, state: i64, sensitivity: i64) {
    write_bitmap(f.storage.as_ref(), "drawers", id, "adjectiveBitmap", (sensitivity << 6) | state);
}

/// A tunnel between two drawers, filed at the room level by the caller with
/// adjective bitmap `adjective`.
pub(super) fn tunnel(id: &str, source: Option<&str>, target: Option<&str>, adjective: i64) -> Tunnel {
    let mut t = Tunnel::new(
        id.to_string(),
        "w".into(),
        "r".into(),
        "w".into(),
        "r2".into(),
        "references".into(),
        "test-agent".into(),
        NOW,
    );
    t.source_drawer_id = source.map(str::to_string);
    t.target_drawer_id = target.map(str::to_string);
    t.adjective_bitmap = adjective;
    t
}

/// The tier a stored tunnel carries, bits 6-11 of its adjective bitmap.
pub(super) fn tunnel_tier(f: &Fixture, id: &str) -> i64 {
    (f.estate.get_tunnel(id).expect("get tunnel").unwrap_or_else(|| panic!("{id}: no tunnel")).adjective_bitmap >> 6) & 63
}

/// What one expunge did, read back from the store, for comparing outcomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ExpungeView {
    /// The stored state is Tombstoned (33) after the call.
    tombstoned: bool,
    /// The stored state raw and content are the same as before the call.
    row_unchanged: bool,
    /// Drawers the outcome lists as scrubbed (the target and each admitted sibling).
    scrubbed: usize,
    /// Lineage siblings the outcome lists as refused.
    refused_siblings: usize,
    /// Records skipped above the caller's unlock.
    pub(super) skipped_above_unlock: usize,
    /// Records skipped as not exportable.
    skipped_not_exportable: usize,
    /// The outcome carries the target's gate event.
    event_present: bool,
}

/// The variant name of a refusal. The message is not compared: a refusal text
/// may carry the undeclared raw, and two raws must compare the same.
fn refusal_kind(error: &LocusKitError) -> &'static str {
    match error {
        LocusKitError::InvalidContent(_) => "InvalidContent",
        LocusKitError::DisciplineViolation { .. } => "DisciplineViolation",
        LocusKitError::DrawerNotFound { .. } => "DrawerNotFound",
        _ => "other",
    }
}

/// Runs one expunge of `id` under `ceiling` and reads the result back. `before`
/// is the stored (state raw, content) the caller captured before the call.
pub(super) fn expunge_view(
    f: &Fixture,
    id: &str,
    ceiling: AdjectiveSensitivity,
    now: i64,
    before: &(i64, String),
) -> Result<ExpungeView, String> {
    let outcome = f
        .estate
        .expunge(id, "r128 read-up reader axis", true, now, true, ceiling, false)
        .map_err(|e| refusal_kind(&e).to_string())?;
    let after = f.estate.get_drawer(id).expect("get drawer").expect("drawer still stored");
    let state_after = stored_bitmap(f.storage.as_ref(), "drawers", id, "adjectiveBitmap") & 63;
    Ok(ExpungeView {
        tombstoned: state_after == State::Tombstoned.raw_value(),
        row_unchanged: state_after == before.0 && after.content == before.1,
        scrubbed: outcome.scrubbed_ids.len(),
        refused_siblings: outcome.refused_sibling_ids.len(),
        skipped_above_unlock: outcome.skipped_above_unlock,
        skipped_not_exportable: outcome.skipped_not_exportable,
        event_present: outcome.event.is_some(),
    })
}

/// Reads the stored (state raw, content) of a drawer, for `expunge_view`.
pub(super) fn before_state(f: &Fixture, id: &str) -> (i64, String) {
    let state = stored_bitmap(f.storage.as_ref(), "drawers", id, "adjectiveBitmap") & 63;
    let content = f.estate.get_drawer(id).expect("get drawer").expect("drawer").content;
    (state, content)
}

/// The view of an expunge that tombstoned its one target and scrubbed nothing
/// else (a lineage-free drawer).
pub(super) fn tombstoned_view() -> ExpungeView {
    ExpungeView {
        tombstoned: true,
        row_unchanged: false,
        scrubbed: 1,
        refused_siblings: 0,
        skipped_above_unlock: 0,
        skipped_not_exportable: 0,
        event_present: true,
    }
}

/// The view of an expunge that skipped its target above the unlock: nothing
/// written, one record counted.
pub(super) fn skipped_view() -> ExpungeView {
    ExpungeView {
        tombstoned: false,
        row_unchanged: true,
        scrubbed: 0,
        refused_siblings: 0,
        skipped_above_unlock: 1,
        skipped_not_exportable: 0,
        event_present: false,
    }
}
