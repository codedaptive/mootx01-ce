// rag_wiring_parity.rs — conformance gate for the GLK_RAG_WIRING_001
// Rust parity changes.
//
// Mirrors `RAGWiringTests.swift` and `VectorSimilaritySignalProximityTests.swift`. Covers:
//
// 1. ExternalCorpus::hybrid_recall routes through the canonical-content engine and
//    returns results for ingested content.
// 2. ExternalCorpus::hybrid_recall returns empty vecs for empty-content
//    entries.
// 3. ExternalCorpus::hybrid_recall on an empty engine returns empty results.
// 4. VectorSimilaritySignal with pre-populated vectors emits real
//    AssociateFrames for pairs within the proximity threshold.
// 5. VectorSimilaritySignal does not emit AssociateFrames for distant pairs.

mod corpus_lane;
mod external_corpus;
mod support;
mod vector_signal;
