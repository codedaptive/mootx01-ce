//! Drawer structural fingerprint derivation.
//!
//! Derives a drawer's 256-bit structural fingerprint, the estate's
//! coordinate system for structural similarity (cookbook § 3). LocusKit
//! glue over the substrate-types SimHash machinery.
//!
//! A fingerprint is four 64-bit SimHash blocks, each a projection of
//! one facet of the row through a hyperplane family:
//!
//! - block 0: bitmap-LSH — the 192-bit adjective/operational/provenance
//!   bitmap triple
//! - block 1: lattice-LSH — UDC prefix, Q-ID direct, Q-ID closure
//! - block 2: lineage+temporal — lineage hash, capture week, posture
//!   fields
//! - block 3: channel+source — channel, source type, capture channel,
//!   sensitivity, estate hash
//!
//! The families come from `EstateFingerprintFamilies`, which derives
//! four independent seeds from the estate UUID per
//! `deterministic fingerprint seed derivation`. Determinism is the
//! contract: two rows with identical fields, even on independently
//! started replicas of one estate, produce bit-identical fingerprints.
//!
//! Cross-noun compatibility (invariant I-17): a drawer does not carry
//! the AmbientSample-specific facets (defer pattern, completion bucket,
//! behavioral recency, stream-source bitset). Those sub-fields take the
//! deterministic null value zero, which keeps Hamming distance
//! well-defined across noun types.
//!
//! The lattice block's taxonomic-closure facet (`qid_closure_hash`) is
//! populated when a drawer carries a `wikidata_qid` with P31/P279 ancestors
//! in the pinned Q-ID closure snapshot. The block hashes the `fnv::hash16` of
//! the sorted-numeric, `"|"`-joined ancestor list. A drawer with no QID or no
//! ancestors falls back to the deterministic null zero, identical to the
//! cross-noun null above.

// Substrate primitives (SimHash, Hamming distance, Fingerprint256 ops) live in
// substrate-types, substrate-kernel and substrate-ml. Use them; do not
// reimplement them in this crate.

// FNV-1a is a SubstrateTypes public atomic (I-25). DrawerFingerprint consumes
// `substrate_types::fnv::hash64` and `substrate_types::fnv::hash16` by name.

mod capture_week_bucket;
mod estate_fingerprint_families;
mod estate_fingerprint_families_methods;
#[cfg(test)]
mod tests;
mod udc_prefix_hash;
mod uuid_text;

pub use self::capture_week_bucket::capture_week_bucket;
pub use self::estate_fingerprint_families::EstateFingerprintFamilies;
pub use self::udc_prefix_hash::udc_prefix_hash;
pub use self::uuid_text::uuid_text;
