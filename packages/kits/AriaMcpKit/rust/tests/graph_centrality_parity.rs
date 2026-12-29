// graph_centrality_parity.rs
//
// Conformance + behaviour coverage for the graph-centrality PRODUCER. The
// producer is the cadence wrapper (governor duty `graph_centrality_duty`) that
// fills the recall `graph` score column. It computes per-drawer eigenvalue
// centrality and registers the GraphCache that the matrixAware/unionBest recall
// reads.
//
// Proofs:
//   - faithful-wrapper: build_centrality_graph + compute_centrality_scores equal
//     a DIRECT neuron_kit::keystones call on the same (node_ids, edges) graph;
//   - structure sanity: the hub of a star outranks its spokes;
//   - kg_facts edges: drawers sharing a subject are bonded with no tunnel;
//   - totality: an empty estate yields an empty cache, edgeless scores
//     uniformly;
//   - cadence: the producer fires on the first tick and respects its interval;
//   - end-to-end: after a tick, a unionBest+matrixAware recall reads a non-zero
//     `graph` column for the hub (proving registration on the coordinator).
//
// The tests live in `graph_centrality_parity/`; `support.rs` holds the pinned
// clock and the capture, star, cache and governor harness.

mod support;
mod producer_cache;
mod cadence;
mod recall_column;
