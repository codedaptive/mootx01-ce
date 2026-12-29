// fact_vector_reads_parity.rs
//
// Cross-port golden pins for the five fact reads (`fact_vectors.rs`). One
// shared fixture per read under ../Tests/Conformance/, loaded unchanged from
// the Swift twin `FactVectorReadsCrossPortFixtureTests`:
//
//   fact_vector_nearest_fixture.json            facts_nearest (Vector probe)
//   fact_vector_lexical_fixture.json            facts_matching_text
//   fact_vector_memories_for_fact_fixture.json  memories_for_fact
//   fact_vector_facts_for_memory_fixture.json   facts_for_memory
//   fact_vector_facts_like_fact_fixture.json    facts_like_fact
//
// `memories_for_facts` (the batch form) is pinned against `memories_for_fact`
// on the memories_for_fact fixture's estate: every fixture fact, a repeated
// id and an unknown id, at several limits, must read exactly as the single
// read.
//
// Each fixture carries the facts, the drawers, their int8 rows and scales,
// the probe and the expected ordered ids with scores and halves. The rows
// are written straight through `VectorStore::write_span_vectors` under the
// fixture's model id, made the estate's active `encoder_models` row; no
// encoder is registered, so nothing is encoded. Drawer ids are minted at
// capture, so fixtures name drawers by key. Scores compare exactly (f32 for
// the vector reads, f64 for the BM25 read).

mod reads;
mod run;
mod support;
