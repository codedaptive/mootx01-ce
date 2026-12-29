// SimHash.swift
//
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
// per Hyperplane.sign(over:).
//
// The full row fingerprint is four 64-bit SimHash blocks under
// four distinct hyperplane families (H_0..H_3). Each block hashes
// a different aspect of the row (§ 3.2–§ 3.5).
//
// Cost: no timing figures are recorded in this file. The hot path is
// memory-bandwidth-bound rather than compute-bound (cookbook § 17.5).
// The batch entry point is a plain loop over the single-row path and
// does not amortize work across rows.

import Foundation

/// SimHash block construction (cookbook § 3.6). Stateless: the caller
/// supplies the hyperplane family for each block.
public enum SimHash {

    /// Computes one 64-bit SimHash block over input vector `v`
    /// using the given hyperplane family. The `family.blockIndex`
    /// is informational; the caller is responsible for routing
    /// the correct family to each block.
    ///
    /// Reference algorithm (cookbook § 3.6):
    ///
    ///   for k in 0..63:
    ///       result_bit_k = 1 if sign(<v, family.planes[k]>) > 0 else 0
    @inlinable
    public static func block(over v: [UInt64],
                             family: HyperplaneFamily) -> UInt64 {
        var result: UInt64 = 0
        for k in 0..<64 {
            if family.planes[k].sign(over: v) {
                result |= (UInt64(1) << k)
            }
        }
        return result
    }

    /// Computes a full 256-bit fingerprint from the four block
    /// input vectors and the four hyperplane families (H_0..H_3)
    /// passed in. For an estate, LocusKit builds those families from
    /// the estate UUID (LOCUSKIT_SPEC B-7c).
    /// The caller assembles the input vectors per § 3.2–§ 3.5;
    /// this function does the math.
    public static func fingerprint(bitmapInput: [UInt64],
                                    latticeInput: [UInt64],
                                    lineageTemporalInput: [UInt64],
                                    channelSourceInput: [UInt64],
                                    families: [HyperplaneFamily]) -> Fingerprint256 {
        precondition(families.count == 4, "must supply H_0..H_3")
        return Fingerprint256(
            block0: block(over: bitmapInput,         family: families[0]),
            block1: block(over: latticeInput,        family: families[1]),
            block2: block(over: lineageTemporalInput, family: families[2]),
            block3: block(over: channelSourceInput,  family: families[3])
        )
    }

    /// Batched fingerprint computation for N rows. Returns
    /// fingerprints in the same order as inputs.
    ///
    /// The implementation is a straightforward loop over
    /// `fingerprint`. Any vectorized batch path must produce output
    /// bit-identical to this loop for every input.
    public static func fingerprintBatch(bitmapInputs: [[UInt64]],
                                         latticeInputs: [[UInt64]],
                                         lineageTemporalInputs: [[UInt64]],
                                         channelSourceInputs: [[UInt64]],
                                         families: [HyperplaneFamily]) -> [Fingerprint256] {
        let n = bitmapInputs.count
        precondition(latticeInputs.count == n &&
                     lineageTemporalInputs.count == n &&
                     channelSourceInputs.count == n,
                     "all input arrays must have equal count")
        var out = [Fingerprint256]()
        out.reserveCapacity(n)
        for i in 0..<n {
            out.append(fingerprint(
                bitmapInput: bitmapInputs[i],
                latticeInput: latticeInputs[i],
                lineageTemporalInput: lineageTemporalInputs[i],
                channelSourceInput: channelSourceInputs[i],
                families: families))
        }
        return out
    }

    /// Convenience: build a `Fingerprint256` from four 64-bit
    /// subhashes (one per block) and the four hyperplane families.
    /// Each subhash is wrapped as a single-word input vector and
    /// fed through the canonical `block(over:family:)`. Used by
    /// ambient feature extractors (cookbook § 3.9) which produce a
    /// per-block subhash digest from the raw stream payload.
    public static func fingerprint(fromSubhashes subhashes: [UInt64],
                                    hyperplanes: [HyperplaneFamily]) -> Fingerprint256 {
        precondition(subhashes.count == 4, "need exactly 4 subhashes")
        precondition(hyperplanes.count == 4, "need exactly 4 hyperplane families")
        return Fingerprint256(
            block0: block(over: [subhashes[0]], family: hyperplanes[0]),
            block1: block(over: [subhashes[1]], family: hyperplanes[1]),
            block2: block(over: [subhashes[2]], family: hyperplanes[2]),
            block3: block(over: [subhashes[3]], family: hyperplanes[3])
        )
    }
}

// MARK: - Conformance notes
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
