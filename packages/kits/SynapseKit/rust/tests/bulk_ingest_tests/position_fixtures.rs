//! The position fixtures: inputs at a position and the checks on live sidecar
//! counts, last payloads and distinct positions.

use super::*;

// ── Same-batch revisions: one batch carries two revisions of one position ─────

/// Builds one payload at an explicit logical position. The same_batch_*.rs tests vary
/// only `vector_index`, `model_id` and `model_version` between records.
pub(super) fn position_input(
    item_id: &str,
    vector_index: u32,
    model_id: &str,
    model_version: &str,
    engram: Engram,
) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index,
        payload: VectorPayload::from_engram(&engram),
        model_id: model_id.to_string(),
        model_version: model_version.to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// Asserts the sidecar file on disk holds `expected` live slots. Reads the file
/// only: no table query and no index build.
pub(super) fn assert_sidecar_live_count(path: &Path, expected: usize) {
    let (on_disk, _stamp) =
        ResidentArrayStore::read_sidecar(path).expect("sidecar must be on disk and parse");
    assert_eq!(
        on_disk.live_count(),
        expected,
        "live slots in the sidecar on disk"
    );
}

/// Post-write contract for two `model_version "1"` records of one logical
/// position, the second at Engram(7,0,0,0): one live slot, still `"1"`, and a
/// query sees only the second payload (distance 0 at Engram(7,0,0,0), distance 3
/// at the zero probe).
pub(super) fn assert_one_live_last_payload_same_version(store: &VectorStore) {
    let live = live_versioned_slots(store);
    assert_eq!(
        live.len(),
        1,
        "exactly one live slot must hold versioned/test-model; live slots: {live:?}"
    );
    assert_eq!(
        live[0].3, "1",
        "the live slot must keep model_version \"1\"; live slots: {live:?}"
    );

    let at_last = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
        .expect("find at last payload");
    assert_eq!(
        at_last.len(),
        1,
        "query at the last payload must return 1 hit; got {at_last:?}"
    );
    assert_eq!(at_last[0].distance, 0);

    let at_zero = store
        .find_nearest(&Engram::new(0, 0, 0, 0), "test-model", 10)
        .expect("find at zero probe");
    assert_eq!(
        at_zero.len(),
        1,
        "query at the zero probe must return 1 hit (last payload at distance 3); got {at_zero:?}"
    );
    assert_eq!(at_zero[0].distance, 3);
}

/// Control for distinct logical positions: after a batch of three records (two
/// at versioned/test-model with vector_index 0 and 1, one at versioned/other-model),
/// the test-model query returns both test-model records and the other-model
/// query returns its one record.
pub(super) fn assert_distinct_positions_survive(store: &VectorStore) {
    let hits = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
        .expect("find test-model");
    let got: Vec<(&str, i32)> = hits
        .iter()
        .map(|h| (h.item_id.as_str(), h.distance))
        .collect();
    assert_eq!(
        got,
        vec![("versioned", 0), ("versioned", 3)],
        "both test-model positions must survive; got {hits:?}"
    );

    let others = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "other-model", 10)
        .expect("find other-model");
    assert_eq!(others.len(), 1, "the other-model position must survive; got {others:?}");
    assert_eq!(others[0].distance, 0);
}
