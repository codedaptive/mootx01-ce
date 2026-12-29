// codechi:test zit
//! Recovery beside a shadow generation: a committed shadow batch keeps the serving
//! graph resident, and recovery keeps the cumulative shadow peak.

use super::*;

/// A shadow batch committed in a caller transaction leaves the serving graph and float index
/// resident, at the serving generation, with no rebuild. The batch is staged both with no
/// deferred window open and inside one that opens before the caller transaction. A publish that
/// drains the commit's notification changes none of that, and the serving query serves only
/// serving rows.
#[test]
fn shadow_transaction_keeps_serving_graph_resident() {
    for deferred in [false, true] {
        let case = format!("deferred={deferred}");
        let rig = Rig::new(false);
        let serving = [
            float_input(MODEL, "f-0", &[1.0, 0.0, 0.0, 0.0]),
            float_input(MODEL, "f-1", &[0.0, 1.0, 0.0, 0.0]),
            float_input(MODEL, "f-2", &[0.0, 0.0, 1.0, 0.0]),
        ];
        rig.store.add_payloads(&serving).expect("serving float rows");
        let probe = [1.0_f32, 0.0, 0.0, 0.0];
        assert!(!rig.store.float_index_resident(MODEL), "{case}: setup: no query has built the float index");
        rig.store
            .find_nearest_float(&probe, MODEL, 3, FloatMetric::Cosine)
            .expect("serving query");
        assert!(rig.store.float_index_resident(MODEL), "{case}: setup: the serving query builds the float index");
        rig.store.rebuild_hnsw_index(MODEL).expect("explicit graph rebuild");
        assert!(rig.store.hnsw_index_resident(MODEL), "{case}: setup: the rebuild leaves a graph resident");
        let graph_rows = rig.store.hnsw_graph_row_count(MODEL).expect("graph rows");
        assert!(graph_rows > 0, "{case}: setup: the rebuild persists the graph");
        let generation = rig.store.serving_generation(MODEL).expect("serving generation");
        let builds = rig.store.hnsw_build_count_for(MODEL);

        rig.store.begin_shadow_generation(&[MODEL]).expect("begin shadow");
        if deferred {
            rig.store.begin_deferred_index().expect("begin deferred window before the caller transaction");
        }
        let shadow = [
            float_input(MODEL, "shadow-new", &[0.0, 0.0, 0.0, 1.0]),
            float_input(MODEL, "f-1", &[0.5, 0.5, 0.0, 0.0]),
        ];
        stage_in_transaction(&rig.storage, &rig.store, &shadow, true);
        rig.store.publish_resident_index().expect("publish after the shadow commit");

        assert!(rig.store.float_index_resident(MODEL), "{case}: the serving float index must stay resident");
        assert!(rig.store.hnsw_index_resident(MODEL), "{case}: the serving graph must stay resident");
        assert_eq!(
            rig.store.hnsw_build_count_for(MODEL),
            builds,
            "{case}: a shadow commit must not rebuild the graph"
        );
        assert_eq!(
            rig.store.hnsw_graph_row_count(MODEL).expect("graph rows"),
            graph_rows,
            "{case}: the persisted serving graph must be unchanged"
        );
        assert_eq!(
            rig.store.serving_generation(MODEL).expect("serving generation"),
            generation,
            "{case}: the serving generation must be unchanged"
        );
        let hits = rig
            .store
            .find_nearest_float(&probe, MODEL, 10, FloatMetric::Cosine)
            .expect("serving query");
        let mut served: Vec<&str> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
        served.sort_unstable();
        assert_eq!(served, ["f-0", "f-1", "f-2"], "{case}: only serving rows may be served");
        assert_eq!(
            rig.store.hnsw_build_count_for(MODEL),
            builds,
            "{case}: the serving query must answer from the kept graph"
        );
    }
}

/// The shadow's peak counter is cumulative for the most recent build. Each shadow write adds its
/// bytes, including a second revision of the same position. A rolled-back caller batch adds none.
/// A resident recovery owed by a failed publish must not reduce the counter, and nor may the
/// recovery itself. A committed caller replacement adds. Publication keeps the counter, and the
/// next build's begin resets it.
#[test]
fn recovery_preserves_cumulative_shadow_peak() {
    let rig = Rig::new(true);
    let base = rig.publish_base();
    open_shadow(&rig);
    let bytes_per_row = VectorPayload::from_engram(&engram(0)).bytes.len() as i64;
    let peak = || rig.store.peak_shadow_storage_bytes(SHADOW_MODEL);
    assert_eq!(peak(), SHADOW_ROWS as i64 * bytes_per_row, "the staged shadow rows must be counted");

    rig.store
        .add_payloads(&[input(SHADOW_MODEL, "shadow-0", 41_000)])
        .expect("second revision of shadow-0");
    let current = rows_in(&rig.storage, VECTORS, VECTOR_ORDER)
        .iter()
        .filter(|row| text_of(row, "model_id") == SHADOW_MODEL)
        .count();
    assert_eq!(current, SHADOW_ROWS, "the revision replaces its row, so the current rows stay three");
    assert_eq!(peak(), 4 * bytes_per_row, "a second revision of a shadow position must add its bytes");

    stage_in_transaction(&rig.storage, &rig.store, &inputs(SHADOW_MODEL, &aborted_items()), false);
    assert_eq!(peak(), 4 * bytes_per_row, "a rolled-back caller batch must add nothing");

    rig.owe_publication(6, &base);
    assert_eq!(peak(), 4 * bytes_per_row, "an owed publication must not reduce the counter");
    rig.store.publish_resident_index().expect("recovery publish");
    assert_eq!(
        peak(),
        4 * bytes_per_row,
        "recovery must keep the build's cumulative bytes, not sum the current rows"
    );

    stage_in_transaction(
        &rig.storage,
        &rig.store,
        &inputs(SHADOW_MODEL, &[("shadow-0".to_string(), 43_000)]),
        true,
    );
    assert_eq!(peak(), 5 * bytes_per_row, "a committed caller shadow replacement must add its bytes");

    rig.store.publish_shadow_generation(&[SHADOW_MODEL]).expect("publish shadow");
    assert_eq!(peak(), 5 * bytes_per_row, "publication must keep the last build's counter");

    rig.store.begin_shadow_generation(&[SHADOW_MODEL]).expect("begin the next shadow");
    assert_eq!(peak(), 0, "a new build's begin must reset the counter");
}
