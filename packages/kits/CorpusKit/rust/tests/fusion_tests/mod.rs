// Fusion tests, one subject per child module (declared at the end of this file).
// Fusion integration tests and HybridRecall conformance gate.
//
// Verifies:
//   1. `fuse_scored` (re-exported) produces correct N-lane results.
//   2. Tie-break: equal fused scores → item_id ASC (universal rule).
//   3. Per-lane raw scores flow through to FusedHit.per_lane.
//   4. HybridRecall conformance: the refactored `recall` produces the
//      same ranking as the documented RRF formula for the standard
//      two-lane config (vector_weight=0.6, keyword_weight=0.4, rrf_k=60).
//
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────

use corpus_kit::{fuse, fuse_scored, LaneTag};
use corpus_kit::{
    recall, default_keyword_tokens, BundleStore, Chunk, HybridRecallConfiguration, InvertedIndexStore,
};
use engram_lib::Engram;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use substrate_types::hlc::HLC;
use uuid::Uuid;
use synapsekit::VectorStore;

use crate::serial::shared_lock;

mod fuse_scored;
mod hybrid_recall_conformance;
mod distance_zero_probe;
