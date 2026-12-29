// SimHash construction per cookbook § 3.6.
//
// SimHash is the Locality-Sensitive Hashing variant that produces
// outputs where similar inputs share many bits (the opposite of
// cryptographic hashes). For binary inputs with ±1-valued
// hyperplanes, each output bit is:
//
//   output_bit_k = sign(<v, h_k>)
//
// reduced to popcount comparisons on bit-vector representations
// per Hyperplane::sign.
//
// The full row fingerprint is four 64-bit SimHash blocks under
// four distinct hyperplane families (H_0..H_3). Each block hashes
// a different aspect of the row (§ 3.2..§ 3.5).
//
// Cost: no timing figures are recorded in this file. The hot path is
// memory-bandwidth-bound rather than compute-bound (cookbook § 17.5).
// The batch entry point is a plain loop over the single-row path and
// does not amortize work across rows.

mod block;
mod fingerprint_from_subhashes;
mod fingerprint;
mod fingerprint_batch;

// Input-vector assembly helpers
//
// Per cookbook § 3.2..§ 3.5, each block has a specific input vector
// shape. These helpers build the canonical input vectors from
// row-level fields. They are part of the reference implementation
// because the input encoding is part of the spec; a mismatched
// encoding would silently produce incompatible fingerprints.

mod bitmap_input;
mod lattice_input;
mod lineage_temporal_input;
mod channel_source_input;

pub use bitmap_input::bitmap_input;
pub use block::block;
pub use channel_source_input::channel_source_input;
pub use fingerprint::fingerprint;
pub use fingerprint_batch::fingerprint_batch;
pub use fingerprint_from_subhashes::fingerprint_from_subhashes;
pub use lattice_input::lattice_input;
pub use lineage_temporal_input::lineage_temporal_input;

// Conformance notes
//
// 1. Determinism: SimHash output depends only on input vector +
//    hyperplane family. An estate's family is fixed: LocusKit derives
//    its base seed from the estate UUID (LOCUSKIT_SPEC B-7c), so the
//    same UUID rebuilds the same planes. Two rows with identical
//    bitmaps, lattice anchors, lineages, and provenance produce
//    bit-identical fingerprints, even across independently-started
//    replicas of the same estate.
//
// 2. Cross-noun compatibility (I-17): blocks with missing fields
//    (e.g. AmbientSample has no lineage_id) use a deterministic
//    null hash (zero is acceptable; the cookbook leaves the exact
//    null value as an implementation choice as long as it is
//    deterministic and stable).
//
// 3. Federation: pairing scopes (household, fleet, company,
//    industry, MSP) use their own HyperplaneFamily generated from a
//    caller-supplied pairing seed, keyed `H_shared_<case>_<peer8>` by
//    the federation layer. SimHash with that family
//    produces fingerprints compatible across paired estates.
//    Pairing algebra (cookbook § 12.1) — reflexive, symmetric,
//    NOT transitive — is enforced by the federation layer; the
//    SimHash math is the same regardless of scope.

#[cfg(test)]
mod tests;
