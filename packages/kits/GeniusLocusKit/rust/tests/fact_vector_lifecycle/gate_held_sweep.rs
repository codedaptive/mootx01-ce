use std::sync::Arc;

use super::support::{file, provision, rows, StubEncoder, MODEL_ID, NOW};

#[test]
fn retired_sweep_waits_while_the_foreground_gate_is_busy() {
    let (mut coord, h, store, _) = provision();
    coord.register_span_encoder(&h, Arc::new(StubEncoder::new()));
    file(&coord, &h, "fact-waiting", "alpha project", "the beta team");
    coord.estate_for(&h).unwrap().withdraw_kg_fact("fact-waiting", "test", None, NOW).expect("withdraw");
    assert_eq!(rows(&store, "fact-waiting", MODEL_ID).len(), 2);

    let ticket = coord.foreground_gate().enter();
    coord.run_span_encode_batch_with(&h, Some(&StubEncoder::new()), &store, 64, NOW).expect("busy batch");

    assert_eq!(rows(&store, "fact-waiting", MODEL_ID).len(), 2, "no sweep while a foreground call holds the gate");
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 1);

    drop(ticket);
    coord.run_span_encode_batch_with(&h, Some(&StubEncoder::new()), &store, 64, NOW).expect("calm batch");

    assert!(rows(&store, "fact-waiting", MODEL_ID).is_empty(), "the next calm batch sweeps the retired holder");
    assert_eq!(coord.estate_for(&h).unwrap().count_retired_fact_vector_holders().unwrap(), 0);
}
