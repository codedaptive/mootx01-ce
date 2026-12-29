// codechi:test zit
//! Install-guard test: gate 5, a shadow batch keeps the serving graph resident.

use super::*;

/// Gate 5 (SPEC B-16a): a float batch into a shadow
/// generation touches no resident structure of the serving generation. The
/// serving graph stays resident, the serving float index and live count are
/// kept, and the next query answers from that graph at the unchanged serving
/// generation, without a rebuild. The batch does not bump the serving
/// model's membership epoch either: a rebuild whose table read precedes a
/// shadow batch still installs.
#[test]
fn shadow_batch_keeps_serving_graph_resident() {
    let (_scratch, store, vectors) = seed();
    // A serving query builds the float index beside the resident graph.
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("serving query");
    let serving_gen = store.serving_generation(MODEL).expect("serving generation");
    let live_before = live_float_count(&store);
    assert!(store.float_index_resident(MODEL), "setup: the serving query must build the float index");
    assert_eq!(live_before, Some(COUNT as u32), "setup: the live count must cover the seeded rows");
    let builds_before = store.hnsw_build_count_for(MODEL);

    store.begin_shadow_generation(&[MODEL]).expect("begin shadow");
    // A new item and a new vector at a serving item's position, both into the shadow.
    let x = fresh_vector();
    store
        .add_payloads(&[shadow_input("shadow-new", &x), shadow_input("item-3", &x)])
        .expect("shadow batch");

    assert!(store.hnsw_index_resident(MODEL), "the serving graph must stay resident across a shadow batch");
    assert!(store.float_index_resident(MODEL), "the serving float index must stay resident across a shadow batch");
    assert_eq!(live_float_count(&store), live_before, "a shadow batch must not move the serving live count");

    // The serving query answers from the kept graph at the same generation,
    // and serves no shadow row.
    let hits = store.find_nearest_float(&x, MODEL, COUNT, FloatMetric::Cosine).expect("query");
    assert!(!hits.iter().any(|h| h.item_id == "shadow-new"),
        "a shadow row must not be served before publish; got {:?}", ids(&hits));
    let own = store.find_nearest_float(&vectors["item-3"], MODEL, 1, FloatMetric::Cosine).expect("query");
    assert_eq!(own.first().map(|h| h.item_id.as_str()), Some("item-3"),
        "the serving row keeps its serving vector; got {:?}", ids(&own));
    assert_eq!(store.serving_generation(MODEL).expect("serving generation"), serving_gen,
        "a shadow batch must not move the serving generation");
    assert_served_from_graph(&store, "gate 5");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before,
        "gate 5: the queries must be answered by the kept graph, not a rebuilt one");

    // The membership epoch: a shadow batch between a rebuild's table read and
    // its install leaves the install standing.
    let y = SplitMix64 { state: 0x0345_2026_1022_B16A }.unit_vector();
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, move |s| {
        s.add_payloads(&[shadow_input("shadow-during-rebuild", &y)]).expect("interleaved shadow batch");
    });
    store.rebuild_hnsw_index(MODEL).expect("rebuild");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before + 1,
        "a shadow batch must not bump the serving model's membership epoch: \
         the rebuild whose read preceded it must install");
    assert!(store.hnsw_index_resident(MODEL), "gate 5: the rebuilt graph must be resident");
}
