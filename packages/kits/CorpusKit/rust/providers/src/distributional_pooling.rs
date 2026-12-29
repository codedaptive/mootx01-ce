//! The ONE pooling function that turns a bag of terms into a unit document
//! vector for the sparse-index distributional family (Random Indexing).
//! Documents at index time and queries at recall time go through this
//! same function, so the two sides of a cosine comparison are built the same
//! way — a document's own opening sentence lands on the document.
//!
//! The composition and every float operation are fixed, so the same basis and
//! text produce the same bits in both ports.
//!
//! ## Why weighting and centring are both required
//!
//! A plain sum of every token's context vector is dominated by the terms
//! that appear in most documents: their context vectors are the largest (they
//! co-occur with everything) and they occur in every long text. Every
//! document therefore points at one shared direction — the corpus mean — and
//! pairwise cosines sit near 1 regardless of content (measured 0.999 for RI
//! on a 13,817 drawer estate). Two fixes, each necessary:
//!
//!   1. IDF weighting shrinks the contribution of a term that appears in many
//!      documents (a term in every document weighs exactly 0).
//!   2. Mean-direction removal subtracts whatever shared component survives
//!      the weighting. It is a projection, `u − (u·m̂) m̂`, not a translation:
//!      scale-free (a long document and a short query are treated
//!      identically) and it needs only the DIRECTION of the corpus mean.
//!
//! ## The pooling function
//!
//!   pool(terms):
//!     1. distinct(terms), ordered by UTF-8 bytes — a set function of the bag.
//!     2. raw = Σ idf(t) · vector(t) over the distinct terms that have a
//!        vector (OOV terms and idf-0 terms contribute nothing).
//!     3. u = l2_normalize(raw)
//!     4. v = u − (u · m̂) m̂
//!     5. result = l2_normalize(v); an all-zero result is "no signal" (None).
//!
//! ## The corpus-mean direction
//!
//!   m = Σ_t df(t) · idf(t) · vector(t), keys in UTF-8 order;  m̂ = l2_normalize(m)
//!
//! Under the binary term weighting the pooling uses, Σ_d raw_d equals this
//! sum exactly, so m̂ IS the direction of the mean raw document vector — and
//! it is a closed form over the maintained counts (df, N) and the vector
//! table, which is what lets the counts path fit the same bytes as the
//! corpus path without a second pass over the documents.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// L2 normalisation and the dot product come from
// substrate_kernel::float_vec_ops. Only the composition lives here.
// ─────────────────────────────────────────────────────────────────

mod mean_direction;
mod pool;
mod remove_mean_direction;

pub use mean_direction::mean_direction;
pub use pool::pool;
pub use remove_mean_direction::remove_mean_direction;

#[cfg(test)]
mod tests;
