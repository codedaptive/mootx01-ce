// The one support file of the container_fingerprint_coverage_tests suites (small-files rule 4): every
// fixture and helper the suites use lives here, so it runs to 182 lines, past the 150 limit.

use super::*;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn make_estate() -> (Estate, Arc<InMemoryDrawerStore>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("cov-owner"), None).unwrap();
    (estate, store)
}

/// Snapshot every row in the `container_fingerprints` table as a
/// deterministically ordered `(wing, room, fingerprint)` list.
///
/// `room_level_entries` deliberately excludes the wing-rollup rows
/// (`room == ""`), so those are fetched separately and folded in — a rebuild
/// that got the rollups wrong while getting the rooms right must still fail
/// the comparison. The final sort by `(wing, room)` makes the snapshot
/// independent of storage iteration order, so an equality failure means the
/// aggregate genuinely differs rather than that the rows came back shuffled.
pub(super) fn fingerprint_snapshot(
    fp_store: &ContainerFingerprintStore,
) -> Vec<(String, String, ContainerFingerprint)> {
    let mut rows: Vec<(String, String, ContainerFingerprint)> = fp_store
        .room_level_entries()
        .unwrap()
        .into_iter()
        .map(|e| (e.wing, e.room, e.fingerprint))
        .collect();
    let wings: BTreeSet<String> = rows.iter().map(|(w, _, _)| w.clone()).collect();
    for w in wings {
        if let Some(f) = fp_store
            .get(&w, ContainerFingerprintStore::WING_ROLLUP_ROOM)
            .unwrap()
        {
            rows.push((
                w,
                ContainerFingerprintStore::WING_ROLLUP_ROOM.to_string(),
                f,
            ));
        }
    }
    rows.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    rows
}

/// A bit no real flag occupies; ORed into the aggregate to dirty it ahead of
/// a rebuild.
///
/// `add_drawer` already folds each capture into the room and wing aggregates
/// incrementally, so straight after the fixture is built the table ALREADY
/// holds the right answer. A rebuild that silently skipped containers would
/// therefore be invisible — the capture-time rows would carry the comparison.
/// Poisoning every row first removes that safety net: only a container the
/// rebuild actually visits gets its row replaced (`put` writes a whole row),
/// so any container the rebuild misses keeps the poison and is caught.
pub(super) const POISON: i64 = 1 << 40;

/// OR [`POISON`] into every container row that currently exists.
///
/// Returns the number of room-level rows poisoned, so a caller can assert the
/// fixture was non-empty rather than trusting a silent no-op.
pub(super) fn poison_every_container(fp_store: &ContainerFingerprintStore, now: i64) -> usize {
    let entries = fp_store.room_level_entries().unwrap();
    for e in &entries {
        // `or_in` also ORs into the wing-rollup row, so the rollups are
        // poisoned alongside their rooms.
        fp_store
            .or_in(&e.wing, &e.room, POISON, POISON, POISON, now)
            .unwrap();
    }
    entries.len()
}

/// Capture a drawer with an explicit spread across all three bitmap axes so
/// the fixture exercises adjective, operational, and provenance together
/// rather than leaving two of the three at their defaults.
pub(super) fn capture_spread(
    estate: &Estate,
    content: &str,
    room: &str,
    channel: CaptureChannel,
    kind: crate::drawer_operational::ContentKind,
    sensitivity: AdjectiveSensitivity,
    source_type: SourceType,
    now: i64,
) -> crate::drawer::Drawer {
    let mut frame = CaptureFrame::new(
        content,
        channel,
        room,
        LatticeAnchor::udc("004"),
        "fb-tester",
        "model-v1",
    );
    frame.kind = kind;
    frame.sensitivity = sensitivity;
    frame.source_type = source_type;
    estate.capture(frame, now).unwrap()
}

/// Build the multi-room fixture the equivalence test folds over: four active
/// drawers spread across three rooms with distinct values on all three bitmap
/// axes, plus one tombstoned row.
///
/// Returns the estate, the store, and the id of the tombstoned drawer.
pub(super) fn spread_fixture() -> (Estate, Arc<InMemoryDrawerStore>, String) {
    let (estate, store) = make_estate();

    // Room A — two drawers, so the room-level AND fold has something to
    // narrow (a single-drawer room's AND is just that drawer's bitmap and
    // would not distinguish a broken AND from a correct one).
    capture_spread(
        &estate,
        "room a first body text",
        "r-fb-a",
        CaptureChannel::Voiced,
        ContentKind::Prose,
        AdjectiveSensitivity::Normal,
        SourceType::User,
        NOW,
    );
    capture_spread(
        &estate,
        "room a second body text",
        "r-fb-a",
        CaptureChannel::Ocr,
        ContentKind::Code,
        AdjectiveSensitivity::Restricted,
        SourceType::Observed,
        NOW + 1,
    );
    // Room B — different axis combination again.
    capture_spread(
        &estate,
        "room b body text",
        "r-fb-b",
        CaptureChannel::ImportedFile,
        ContentKind::Transcript,
        AdjectiveSensitivity::Restricted,
        SourceType::Observed,
        NOW + 2,
    );
    // The tombstoned row lives in room A, alongside two active siblings.
    //
    // It deliberately does NOT get a room of its own. A container whose ENTIRE
    // active set is tombstoned is never revisited by `rebuild_all` — there is
    // nothing left to fold — so its capture-time row survives and the wing
        // rollup keeps ORing it in. That is existing behaviour and is unrelated to
        // the projected read, so the tombstone goes in a live room. This keeps the
        // fixture measuring the projection.
    let doomed = capture_spread(
        &estate,
        "room a body text that gets expunged",
        "r-fb-a",
        CaptureChannel::Sensor,
        ContentKind::List,
        AdjectiveSensitivity::Normal,
        SourceType::User,
        NOW + 3,
    );
    // Room D — an active row filed after the tombstone, so the tombstone is
    // not the last row in `(eventTime, content, id)` order.
    capture_spread(
        &estate,
        "room d body text",
        "r-fb-d",
        CaptureChannel::Typed,
        ContentKind::StructuredJson,
        AdjectiveSensitivity::Normal,
        SourceType::Observed,
        NOW + 4,
    );

    estate
        .expunge(&doomed.id, "fb fixture tombstone", true, NOW + 5, false, AdjectiveSensitivity::Secret, false)
        .unwrap();

    (estate, store, doomed.id)
}
