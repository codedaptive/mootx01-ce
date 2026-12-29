// codechi:test rit
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use super::support::{NOW, tombstone};
use super::span_estate::{SPAN_MODEL, SPAN_MODEL_VERSION, encoded_estate, span_rows_at, capture_span_indexed};

// MARK: - Fact reads

/// File the fact `subject` `status` `object`, sourced from `source` (a drawer id),
/// and write its two halves: the subject half at vector index 0, the body half
/// at index 1, stamped with the source drawer id. With an encoder registered,
/// filing pays the fact's vectors inline; this write replaces that set, so the
/// planted rows are the only ones the reads see. Returns the fact id.
fn plant_fact(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    subject: &str,
    object: &str,
    source: &str,
    subject_row: [i8; 2],
    body_row: [i8; 2],
) -> String {
    let fact = coord.add_kg_fact(handle, subject, "status", object, source, NOW).expect("add_kg_fact");
    coord
        .vector_store_for(handle)
        .expect("vector store")
        .write_span_vectors(
            &fact.id,
            SPAN_MODEL,
            SPAN_MODEL_VERSION,
            &span_rows_at(source.to_string(), &[subject_row, body_row]),
            NOW,
        )
        .expect("fact rows");
    fact.id
}

/// The drawer ids `memories_for_fact_at` returns for `fact`, best first.
fn memories_of(coord: &EstateCoordinator, handle: &EstateHandle, fact: &str) -> Vec<String> {
    coord
        .memories_for_fact_at(handle, fact, 10, NOW)
        .expect("memories_for_fact_at")
        .into_iter()
        .map(|m| m.drawer_id)
        .collect()
}

/// The drawer ids `memories_for_facts_at` returns for `fact`, best first.
fn batch_memories_of(coord: &EstateCoordinator, handle: &EstateHandle, fact: &str) -> Vec<String> {
    coord
        .memories_for_facts_at(handle, &[fact], 10, NOW)
        .expect("memories_for_facts_at")
        .remove(fact)
        .unwrap_or_default()
        .into_iter()
        .map(|m| m.drawer_id)
        .collect()
}

/// The fact ids `facts_for_memory_at` returns for `drawer`, best first.
fn facts_of(coord: &EstateCoordinator, handle: &EstateHandle, drawer: &str) -> Vec<String> {
    coord
        .facts_for_memory_at(handle, drawer, 10, NOW)
        .expect("facts_for_memory_at")
        .into_iter()
        .map(|m| m.fact_id)
        .collect()
}

/// `memories_for_fact` drops a tombstoned drawer. Both drawers' span rows score
/// the fact, so each is a memory of it while live. After the tombstone only the
/// live drawer remains: the tombstoned drawer's rows and LocusKit row are still
/// in place, so only the filter keeps it out.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn memories_for_fact_drops_tombstoned_drawer() {
    let (coord, handle, storage) = encoded_estate();
    let live = capture_span_indexed(&coord, &handle, "the reactor is offline", "reactor-room", &[[100, 0]]);
    let dead = capture_span_indexed(&coord, &handle, "the reactor was offline in the log", "reactor-room", &[[100, 0]]);
    let fact = plant_fact(&coord, &handle, "reactor", "offline", &live, [100, 0], [0, 100]);

    let before = memories_of(&coord, &handle, &fact);
    assert!(before.contains(&live), "the live drawer that states the fact is a memory: {before:?}");
    assert!(before.contains(&dead), "the drawer is a memory of the fact while live: {before:?}");

    tombstone(&dead, &storage);
    let after = memories_of(&coord, &handle, &fact);
    assert!(after.contains(&live), "the live drawer is still a memory after the tombstone: {after:?}");
    assert!(!after.contains(&dead), "the tombstoned drawer is not a memory of the fact: {after:?}");
}

/// `memories_for_facts`, the batch form the scoped recall uses, drops a
/// tombstoned drawer exactly as `memories_for_fact` does.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn memories_for_facts_drops_tombstoned_drawer() {
    let (coord, handle, storage) = encoded_estate();
    let live = capture_span_indexed(&coord, &handle, "the reactor is offline", "reactor-room", &[[100, 0]]);
    let dead = capture_span_indexed(&coord, &handle, "the reactor was offline in the log", "reactor-room", &[[100, 0]]);
    let fact = plant_fact(&coord, &handle, "reactor", "offline", &live, [100, 0], [0, 100]);

    let before = batch_memories_of(&coord, &handle, &fact);
    assert!(before.contains(&live), "the live drawer that states the fact is a memory: {before:?}");
    assert!(before.contains(&dead), "the drawer is a memory of the fact while live: {before:?}");

    tombstone(&dead, &storage);
    let after = batch_memories_of(&coord, &handle, &fact);
    assert!(after.contains(&live), "the live drawer is still a memory after the tombstone: {after:?}");
    assert!(!after.contains(&dead), "the tombstoned drawer is not a memory of the fact: {after:?}");
}

/// `facts_for_memory` reads no facts for a tombstoned drawer. The drawer's own
/// span rows are its probes, and the fact's halves match them, so the fact is
/// read while the drawer is live.
#[test]
fn facts_for_memory_drops_tombstoned_drawer() {
    let (coord, handle, storage) = encoded_estate();
    let drawer = capture_span_indexed(&coord, &handle, "the reactor is offline", "reactor-room", &[[100, 0]]);
    let fact = plant_fact(&coord, &handle, "reactor", "offline", &drawer, [100, 0], [0, 100]);

    let before = facts_of(&coord, &handle, &drawer);
    assert!(before.contains(&fact), "the drawer's fact is read while live: {before:?}");

    tombstone(&drawer, &storage);
    let after = facts_of(&coord, &handle, &drawer);
    assert!(after.is_empty(), "a tombstoned drawer reads no facts: {after:?}");
}
