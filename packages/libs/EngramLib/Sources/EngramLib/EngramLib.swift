// EngramLib.swift
//
// Public API surface. Consumers import EngramLib and call the
// static methods on EngramLib. The underlying kernel selection,
// dispatcher, and reference implementations are not exposed.
//
// Threading model: EngramLib is stateless and thread-safe. The static
// kernel-backed methods and every `EngramLib.Session` share one kernel, resolved once,
// on first use (a module-level global initializes lazily on first access;
// see `_engramLibCachedKernel`). A Session holds only that reference, so
// it is a handle for hot loops, not a way to avoid kernel selection.
//
// Over 150 lines on purpose: the private kernel() serves the kernel-backed
// static verbs (distance, distances, findNearest, union), and Swift private
// does not cross files; the verbs that do not use it stay here so the
// namespace reads in one file.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Consult docs/engineering/HARNESS_REFERENCE.md for substrate primitives
// and their packages before implementing substrate math. The reference also
// identifies orchestration primitives such as AuditGate in SubstrateLib.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import SubstrateKernel

/// EngramLib is the product-facing API for similarity, retrieval,
/// and union over engrams.
///
/// All methods are stateless and thread-safe. Internally the kit
/// uses `PortableKernel.kernelForCurrentPlatform()`, resolved on first
/// use (kernel selection is a runtime choice, SUBSTRATEKERNEL_SPEC § 5.3):
/// it returns `SimdKernel` on arm64 and `ScalarKernel` elsewhere.
/// Consumers do not see kernel types or dispatcher decisions.
///
/// Quick example:
///
/// ```swift
/// let probe = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
/// let estate: [Engram] = loadFromStore()
/// let matches = EngramLib.findNearest(probe: probe,
///                                      in: estate,
///                                      k: 10)
/// ```
public enum EngramLib {

    // MARK: - Distance

    /// Hamming distance between two engrams. Range: 0...256.
    /// Identical engrams return 0; bit-inverses return 256.
    public static func distance(_ a: Engram, _ b: Engram) -> Int {
        return kernel().hammingDistance256(a, b)
    }

    /// Hamming distance from probe to every candidate. Returns an
    /// array with the same count and indexing as `candidates`.
    /// Returns an empty array if `candidates` is empty.
    public static func distances(probe: Engram,
                                 candidates: [Engram]) -> [Int] {
        guard !candidates.isEmpty else { return [] }
        return kernel().hammingDistanceBatch(
            probe: probe, candidates: candidates)
    }

    // MARK: - Nearest neighbor

    /// Find the k nearest candidates to the probe by Hamming
    /// distance. Returns up to k matches sorted by distance
    /// ascending, with ties broken by candidate index ascending.
    ///
    /// - Returns: empty array if `candidates` is empty or `k <= 0`.
    ///            Otherwise returns min(k, candidates.count) matches.
    public static func findNearest(probe: Engram,
                                   in candidates: [Engram],
                                   k: Int) -> [Match] {
        guard k > 0, !candidates.isEmpty else { return [] }
        let raw = kernel().hammingTopK(
            probe: probe, candidates: candidates, k: k)
        return raw.map { Match(index: $0.index, distance: $0.distance) }
    }

    /// Find the single nearest candidate to the probe. Convenience
    /// wrapper over `findNearest(probe:in:k:)` with k=1.
    ///
    /// - Returns: nil if `candidates` is empty.
    public static func findNearest(probe: Engram,
                                   in candidates: [Engram]) -> Match? {
        return findNearest(probe: probe, in: candidates, k: 1).first
    }

    // MARK: - Filtering

    /// Find all candidates within `maxDistance` of the probe.
    /// Returns matches sorted by distance ascending, ties broken
    /// by candidate index ascending.
    ///
    /// - Parameter maxDistance: inclusive upper bound; distances range from 0 to 256.
    /// - Returns: empty array if `candidates` is empty or `maxDistance`
    ///   is negative.
    public static func findWithin(probe: Engram,
                                  in candidates: [Engram],
                                  maxDistance: Int) -> [Match] {
        guard !candidates.isEmpty, maxDistance >= 0 else { return [] }
        let ds = distances(probe: probe, candidates: candidates)
        var hits: [Match] = []
        // Reserve at most 64 slots up front: a radius search is expected to
        // keep few matches, so a larger reservation would mostly go unused.
        // The array grows past 64 if more match.
        hits.reserveCapacity(min(candidates.count, 64))
        for i in 0..<ds.count where ds[i] <= maxDistance {
            hits.append(Match(index: i, distance: ds[i]))
        }
        hits.sort { lhs, rhs in
            if lhs.distance != rhs.distance { return lhs.distance < rhs.distance }
            return lhs.index < rhs.index
        }
        return hits
    }

    // MARK: - Aggregation

    /// Batch Jaccard similarity of `probe` against each candidate, in
    /// candidate order. Set arithmetic is delegated to
    /// `SubstrateTypes.Jaccard.similarity`; this path does not use the kernel.
    public static func jaccardSimilarities(
        probe: Engram, candidates: [Engram]
    ) -> [Double] {
        candidates.map { Jaccard.similarity(probe, $0) }
    }

    /// Bitwise OR-reduction across a set of engrams. The result
    /// has a 1-bit at every position where at least one input had
    /// a 1-bit. Returns the zero engram for an empty input.
    ///
    /// Use case: building cohort engrams, computing the union of
    /// a set's structural features.
    public static func union(_ engrams: [Engram]) -> Engram {
        return kernel().orReduce256(engrams)
    }

    /// Pairwise OR of two engrams.
    public static func union(_ a: Engram, _ b: Engram) -> Engram {
        return a.union(b)
    }

    // MARK: - Session

    /// Create a reusable session. Equivalent to `Session()`.
    public static func session() -> Session {
        return Session()
    }

    // MARK: - Internal

    @inline(__always)
    private static func kernel() -> any SubstrateKernel {
        return _engramLibCachedKernel
    }
}
