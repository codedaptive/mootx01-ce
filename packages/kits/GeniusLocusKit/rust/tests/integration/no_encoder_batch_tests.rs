use genius_locus_kit::fact_vectors::FactVectorBatchResult;
use genius_locus_kit::EstateCoordinator;

use crate::span_encoder_lane_guard_support::file_facts;
use crate::span_encoder_lane_support::{EstateStores, ScriptedSpanEncoder, NOW};

#[test]
fn no_encoder_batches_pay_nothing_and_keep_the_retired_holder() {
    let mut coord = EstateCoordinator::new();
    let handle = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&handle).expect("vector store");
    file_facts(&coord, &handle, 1);
    coord.run_fact_vector_batch(&handle, Some(&ScriptedSpanEncoder::live()), &store, 8, NOW).expect("encode");
    coord.estate_for(&handle).unwrap().withdraw_kg_fact("fact-0", "test", None, NOW).expect("withdraw");
    let holders = || coord.estate_for(&handle).unwrap().count_retired_fact_vector_holders().unwrap();
    let before = holders();

    let fact_batch = coord.run_fact_vector_batch(&handle, None, &store, 8, NOW).expect("fact batch");
    let after_fact_batch = holders();
    let cycle = coord.run_span_encode_batch_with(&handle, None, &store, 8, NOW).expect("span cycle");
    let after_cycle = holders();

    let rows: [(&str, bool); 3] = [
        ("the withdrawn fact is a retired holder", before == 1),
        ("run_fact_vector_batch with no encoder pays nothing and sweeps nothing",
            fact_batch == FactVectorBatchResult::default() && after_fact_batch == 1),
        ("run_span_encode_batch_with with no encoder pays nothing and sweeps nothing", cycle == 0 && after_cycle == 1),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
}
