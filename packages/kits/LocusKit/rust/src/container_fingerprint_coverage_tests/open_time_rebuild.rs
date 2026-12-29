// codechi:test zit
// One behaviour's tests (open-time rebuild); 245 lines, stays whole under the small-files 300-line test rule.
// -----------------------------------------------------------------------
// Open-time rebuild: projected read must be output-identical
//
// `Estate::open`/`create` calls `rebuild_container_fingerprints`, which reads
// the active drawer set through a projected (no-blob) scan. These tests pin
// the property that makes that read legal: the aggregate it produces is
// byte-identical to the one a full-row read produces, and it still covers
// every active row (spec § 11.5).
// -----------------------------------------------------------------------

use super::*;
use super::support::{
    capture_spread, fingerprint_snapshot, make_estate, poison_every_container, spread_fixture, NOW, POISON,
};

/// **The test that matters.** The projected rebuild must produce a
/// byte-identical aggregate to the full-row rebuild, and must cover every
/// active container while doing it.
///
/// ## How the reference output is produced
///
/// Recomputed inside the test, not transcribed from a previous run. The
/// full-row read (`all_drawers`) is still a live trait method, so the second
/// half of this test reproduces the full-row algorithm verbatim: full-row scan,
/// filter tombstones, resolve node names, `rebuild_all`.
/// Both halves run against the same fixture in the same process, and
/// `rebuild_room`/`roll_up_wing` write via `put`, which upserts a complete row
/// — so the second pass fully overwrites the first and the two snapshots are
/// directly comparable.
///
/// ## Why each pass is preceded by a poisoning pass
///
/// Without it this test passes even when the rebuild's scan is truncated to a
/// row limit. `add_drawer` folds each capture into the aggregate as it lands,
/// so the capture-time rows already hold the correct answer, and a rebuild that
/// visited nothing would still compare equal. [`poison_every_container`] sets a
/// bit no real flag uses in every row first. `put` replaces whole rows, so a
/// container the rebuild visits comes back clean and one it skips keeps the
/// poison. The final assertion (no surviving poison) is the § 11.5 completeness
/// check: the aggregate is only sound to prune against if the rebuild covered
/// every active row.
#[test]
fn projected_rebuild_is_output_identical_to_full_row_rebuild() {
    let (_estate, store, _doomed_id) = spread_fixture();
    let fp_store = ContainerFingerprintStore::new(Arc::clone(store.storage())).unwrap();

    // --- Pass 1: the shipping path (projected, no-blob read). ---
    let poisoned = poison_every_container(&fp_store, NOW + 50);
    assert!(
        poisoned >= 3,
        "fixture must span at least three active rooms, got {poisoned}"
    );
    store.rebuild_container_fingerprints(NOW + 100).unwrap();
    let projected = fingerprint_snapshot(&fp_store);

    // Guard the guard: an empty snapshot would make the comparison vacuous.
    assert!(
        projected.len() > poisoned,
        "snapshot must hold every room row plus at least one wing rollup, got {}: {:?}",
        projected.len(),
        projected
    );

    // Completeness: every container the rebuild was responsible for came back
    // without the poison, so none was skipped.
    for (wing, room, fp) in &projected {
        assert_eq!(
            fp.adjective & POISON,
            0,
            "container ({wing}, {room}) kept the poison in adjectiveOR — the rebuild skipped it"
        );
        assert_eq!(
            fp.operational & POISON,
            0,
            "container ({wing}, {room}) kept the poison in operationalOR — the rebuild skipped it"
        );
        assert_eq!(
            fp.provenance & POISON,
            0,
            "container ({wing}, {room}) kept the poison in provenanceOR — the rebuild skipped it"
        );
    }

    // --- Pass 2: the full-row algorithm, reproduced verbatim. ---
    let re_poisoned = poison_every_container(&fp_store, NOW + 150);
    assert_eq!(
        re_poisoned, poisoned,
        "both passes must start from the same poisoned state"
    );
    let active: Vec<crate::drawer::Drawer> = store
        .all_drawers()
        .unwrap()
        .into_iter()
        .filter(|d| d.tombstoned_at.is_none())
        .collect();
    // The full-row read really did carry content — this is what the projected
    // scan avoids, and it confirms pass 2 is the heavier implementation and
    // not an accidental second run of pass 1.
    assert!(
        active.iter().any(|d| !d.content.is_empty()),
        "the full-row read must materialise content, otherwise this is not the pre-fix path"
    );
    let parent_ids: Vec<String> = active.iter().map(|d| d.parent_node_id.clone()).collect();
    let node_names = store.resolve_node_names(&parent_ids).unwrap();
    fp_store.rebuild_all(&active, &node_names, NOW + 100).unwrap();
    let full_row = fingerprint_snapshot(&fp_store);

    assert_eq!(
        projected, full_row,
        "the projected rebuild must produce a byte-identical aggregate to the full-row rebuild"
    );
}

/// The rebuild's read path must never materialise the `content` blob.
///
/// There is no I/O counter on the in-memory storage backend to assert against,
/// so this asserts the projection contract that the rebuild depends on
/// instead: the same fixture, read through the full-row scan, carries content;
/// read through `all_drawers_bounded_projected` — the scan
/// `rebuild_container_fingerprints` uses — every row's content is empty. If a
/// future edit routes the rebuild back through a content-bearing read, the
/// equivalence test above still passes but this one documents which read the
/// rebuild is required to use.
#[test]
fn projected_scan_used_by_the_rebuild_does_not_carry_content() {
    let (_estate, store, _doomed_id) = spread_fixture();

    let full = store.all_drawers().unwrap();
    assert!(
        full.iter().any(|d| !d.content.is_empty()),
        "fixture must store non-empty content for this test to mean anything"
    );

    let projected = store.all_drawers_bounded_projected(None).unwrap();
    assert_eq!(
        projected.len(),
        full.len(),
        "the projected scan must return the same row count as the full-row scan"
    );
    for d in &projected {
        assert!(
            d.content.is_empty(),
            "drawer {} carried content through the projected scan the rebuild uses",
            d.id
        );
    }
    // The five fields the rebuild actually folds must all survive the
    // projection — a projection that dropped one of these would silently
    // change the aggregate.
    for (p, f) in projected.iter().zip(full.iter()) {
        assert_eq!(p.id, f.id, "projected scan must preserve row order");
        assert_eq!(p.parent_node_id, f.parent_node_id);
        assert_eq!(p.tombstoned_at, f.tombstoned_at);
        assert_eq!(p.adjective_bitmap, f.adjective_bitmap);
        assert_eq!(p.operational_bitmap, f.operational_bitmap);
        assert_eq!(p.provenance, f.provenance);
    }
}

/// Opening an estate with no drawers still succeeds, and writes no
/// container rows. `Estate::create` already runs the rebuild once on an empty
/// store; this pins that the projected scan handles the zero-row case.
#[test]
fn rebuild_on_an_empty_estate_succeeds_and_writes_no_rows() {
    let (_estate, store) = make_estate();
    let fp_store = ContainerFingerprintStore::new(Arc::clone(store.storage())).unwrap();

    store.rebuild_container_fingerprints(NOW + 100).unwrap();

    assert!(
        fp_store.room_level_entries().unwrap().is_empty(),
        "an estate with no drawers must produce no container-fingerprint rows"
    );
}

/// Tombstoned rows stay out of the rebuilt aggregate.
///
/// The two drawers share a room and carry disjoint operational bits, so the
/// tombstoned row contributes at least one bit the survivor does not. After
/// the rebuild that bit must be absent from the room aggregate — proof the
/// tombstone filter still runs on the projected read, not just on the
/// full-row one.
#[test]
fn tombstoned_rows_stay_excluded_from_the_rebuilt_aggregate() {
    let (estate, store) = make_estate();

    let survivor = capture_spread(
        &estate,
        "surviving row",
        "r-fb-tomb",
        CaptureChannel::Voiced, // raw 1 → bit 0 of the channel field
        ContentKind::Prose,
        AdjectiveSensitivity::Normal,
        SourceType::User,
        NOW,
    );
    let doomed = capture_spread(
        &estate,
        "row to be tombstoned",
        "r-fb-tomb",
        CaptureChannel::Ocr, // raw 2 → bit 1 of the channel field
        ContentKind::Prose,
        AdjectiveSensitivity::Normal,
        SourceType::User,
        NOW + 1,
    );

    // Read the bitmaps BEFORE the expunge — expunge rewrites the doomed
    // row's operational bitmap (it clears hasCurrentRepresentation).
    let unique_to_doomed = doomed.operational_bitmap & !survivor.operational_bitmap;
    assert_ne!(
        unique_to_doomed, 0,
        "fixture must give the doomed drawer at least one operational bit the survivor lacks"
    );

    estate
        .expunge(&doomed.id, "fb tombstone exclusion", true, NOW + 2, false, AdjectiveSensitivity::Secret, false)
        .unwrap();
    store.rebuild_container_fingerprints(NOW + 100).unwrap();

    let room_fp = store
        .get_container_fingerprint(
            &store
                .resolve_node_names(&[survivor.parent_node_id.clone()])
                .unwrap()
                .get(&survivor.parent_node_id)
                .expect("survivor's node must resolve")
                .0
                .clone(),
            "r-fb-tomb",
        )
        .unwrap()
        .expect("room aggregate must exist after rebuild");

    assert_eq!(
        room_fp.operational & unique_to_doomed,
        0,
        "the tombstoned row's operational bits must not appear in the rebuilt aggregate"
    );
    assert_eq!(
        room_fp.operational, survivor.operational_bitmap,
        "the rebuilt room OR must equal exactly the surviving active row's bitmap"
    );
}
