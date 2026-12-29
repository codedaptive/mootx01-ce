// recall_tombstone_filter.rs
//
// CorpusKit's tombstone rule on every GLK read of the shared VectorStore
// (CORPUSKIT_SPEC I-25, ruling R-71; GENIUSLOCUSKIT_SPEC "Tombstoned content
// leaves every vector read"). A removal whose vector rows a shared
// representation family keeps leaves the rows in the store and the content
// tombstoned in `corpus_index_state` (removed + bit 16). GLK queries that store
// directly, so each entry point the pieces below test must drop the tombstoned content id
// itself, through CorpusKit's batched `removed_content_ids`.
//
// Each test tombstones a drawer the way CorpusKit's remove path does when a
// shared family keeps the rows (`soft_remove(id, now, true)`), so the drawer's
// LocusKit row and its vector rows stay, and then shows the entry point no
// longer returns it. Twin of Swift's RecallTombstoneFilterTests.swift.

mod support;
mod span_estate;
mod failing_tombstones;
mod recall_director_lanes;
mod brain_passes;
mod fact_reads;
mod container_and_arctic_reads;
mod vector_similarity_signal;
mod vector_similarity_read_failures;
mod frontier_and_graph_lanes;
mod text_lanes;
mod bm25_read_failures;
mod brain_pass_read_failures;
mod read_failure_stage_naming;
mod browse_and_graph_read_failures;
mod hamming_read_failures;
mod hamming_lane_stage_naming;
