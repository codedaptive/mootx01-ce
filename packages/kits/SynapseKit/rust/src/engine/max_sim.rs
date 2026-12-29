//! MaxSimScorer: Exact-A (exhaustive) binary MaxSim scorer.
//!
//! Implements binary ColBERT MaxSim late interaction (retrieval algorithms
//! reference §3.B, Exact-A definition) over 256-bit SimHash Engram tokens:
//!
//! ```text
//! MaxSim(Q, D) = Σ_{q ∈ Q} ( 256 − min_{d ∈ D} hamming(q, d) )
//! ```
//!
//! The computation is exhaustive: for every query token, every document token
//! is compared. "Exhaustive" is the correctness guarantee — no document is
//! skipped, no candidate pruning is applied. Documents are ranked by MaxSim
//! descending, ties broken by item_id ascending. This tie-break is MaxSim's
//! own: MaxSim hits carry no vec_hash, so the k-NN engines' (vec_hash, key)
//! rule does not apply here.
//!
//! SCOPE (read before modifying):
//!   This file implements Exact-A only. The MIH-accelerated two-stage variant
//!   (Exact-B) and MIH-based candidate generation are explicitly out of scope
//!   for this module. Exact-A scores every document in the input set.
//!
//! I-7 (arch spec §3.1, §3.4): ALL Hamming distances go through `EngramLib`
//! (which routes to SubstrateKernel). There is no XOR or popcount in this
//! file. A raw popcount here would bypass the four-way conformance gate.
//!
//! Determinism (retrieval algorithms reference §3.C):
//!   1. Token similarity is integer: 256 − hamming(q, d). No floats.
//!   2. Inner reduction is min over hamming. Min ties are value-irrelevant
//!      (only the minimal distance matters, not which token achieved it).
//!   3. Query-token iteration order is input order (fixed for trace
//!      reproducibility; integer addition is commutative so the score value
//!      is independent of query-token order).
//!   4. Documents are iterated in sorted ascending item_id order.
//!   5. Result ordering: (score DESC, item_id ASC), truncated to k.
//!   6. Integer arithmetic only. No floats on this path.
//!
//! This scorer is the conformance reference. Any accelerated
//! variant must produce identical results — it is the oracle.

use std::collections::BTreeMap;

use engram_lib::{Engram, EngramLib};

mod max_sim_hit;
mod max_sim_scorer;
#[cfg(test)]
mod tests;

pub use max_sim_hit::MaxSimHit;
pub use max_sim_scorer::MaxSimScorer;
