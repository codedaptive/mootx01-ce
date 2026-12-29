// brain/signals/vector_similarity.rs
//
// Architecture spec §11.2 row 6. Scans the estate's VectorStore on each
// fire, finds row pairs whose Hamming distance fell below the
// proximity threshold, and emits one `Associate` proposal per candidate
// pair plus a scan-summary diagnostic.
//
// TWO row populations are mined (same lane split as the contradiction
// hunter): drawer-keyed rows under the caller's `model_id`, and — when a
// Corpus is supplied — drawer-keyed rows under the corpus's own model_id,
// the ONLY lane production estates populate (the estate lifecycle
// registers the corpus's shared vector store). Shared-content 1.1 keys
// every row of both lanes by Drawer ID directly, so a hit needs no
// chunk-to-drawer remap and every emitted AssociationFrame carries DRAWER
// ids.
//
// Given the estate Corpus's index state, a CorpusKit-tombstoned drawer is
// neither a probe nor a neighbour (`LiveContentFilter`), the same rule the
// `associate_sweep` verb applies through the shared scan core.

mod association_edge_checker;
mod ladder_neighbours;
mod proximity_pass;
mod proximity_scan_candidates;
mod vector_similarity_signal;

pub use association_edge_checker::AssociationEdgeChecker;
use ladder_neighbours::ladder_neighbours;
pub(crate) use proximity_scan_candidates::proximity_scan_candidates;
pub use vector_similarity_signal::VectorSimilaritySignal;

#[cfg(test)]
mod ladder_tests;
