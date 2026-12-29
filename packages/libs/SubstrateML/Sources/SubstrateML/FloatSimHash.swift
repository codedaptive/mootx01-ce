// FloatSimHash.swift
//
// Float-input SimHash for external embedding providers.
//
// SubstrateTypes's SimHash (SimHash.swift) operates on bitmap
// subhashes from substrate-native feature extraction. External
// embedding providers (MiniLM, BERT, EmbeddingGemma) produce
// dense float vectors; this primitive projects those into the
// canonical 256-bit Fingerprint256 form so similarity comparisons
// work across all providers.
//
// Algorithm:
//   - Generate 256 random hyperplanes from a deterministic seed.
//   - For each bit k in 0..<256: output_bit_k = sign(<v, h_k>).
//   - Pack into four UInt64 blocks per Fingerprint256.
//
// The hyperplane generation is seeded so the same seed produces
// the same projection across runs and across processes; this is
// required for storage and retrieval to round-trip.
//
// `projectBatch(vectors:seed:)` is the batched form of `project`. It
// groups the vectors by dimension and runs each group through one
// SubstrateKernel batch call. Its output is bit-identical to calling
// `project` once per vector.
//
// Cosine similarity is preserved approximately: the Hamming
// distance between two FloatSimHash outputs is proportional to
// the angular distance between the input vectors. See cookbook
// section 3.6 for the proof.

import Foundation
import Synchronization
import SubstrateTypes
import SubstrateKernel

public enum FloatSimHash {

    /// Project a float vector to a 256-bit Fingerprint256 via
    /// signed hyperplane projection.
    ///
    /// - Parameters:
    ///   - vector: dense input vector (any dimension; 384 for
    ///     MiniLM, 768 for BERT base, 768 for EmbeddingGemma 300M).
    ///   - seed: deterministic seed for hyperplane generation. Same
    ///     seed always produces the same projection. Different
    ///     providers should use different seeds so their fingerprints
    ///     are model-tagged independent of vector content.
    public static func project(vector: [Float], seed: UInt64) -> Fingerprint256 {
        guard !vector.isEmpty else {
            return Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
        }
        // Single canonical leaf: project routes through the SubstrateKernel
        // dispatch op (SUBSTRATEKERNEL_SPEC § 5.4) rather than an inline loop.
        // `planes(seed:dim:)` materializes the ±1 hyperplane set; the kernel
        // applies it (pure signed-sum-and-sign). The platform kernel is selected
        // once and cached — re-selecting per call would re-run backend detection
        // and telemetry on the hot encode path. Backend choice is made inside
        // the kernel, so this call site does not change with it.
        return Self.dispatchKernel.floatSimHashProject(
            vector: vector,
            planes: cachedPlanes(seed: seed, dim: vector.count))
    }

    /// Project a batch of float vectors. Element `i` of the result is
    /// `project(vector: vectors[i], seed: seed)`, bit for bit, for every `i`.
    ///
    /// The vectors may differ in dimension. An empty vector projects to the
    /// zero fingerprint, as in `project`. The result has one fingerprint per
    /// input, in input order.
    ///
    /// Routing: a batch of zero or one vector maps the single-vector op
    /// directly, because SUBSTRATEKERNEL_SPEC § 5.4 keeps batch size one on
    /// the single-vector path. From two vectors up, the non-empty vectors are
    /// grouped by dimension, and each group makes one `floatSimHashProjectBatch`
    /// call on the planes for its (seed, dim). Results are written back by
    /// index, so the order in which the groups run cannot change the output.
    ///
    /// - Parameters:
    ///   - vectors: dense input vectors, each of any dimension.
    ///   - seed: deterministic seed for hyperplane generation, as in `project`.
    public static func projectBatch(vectors: [[Float]], seed: UInt64) -> [Fingerprint256] {
        guard vectors.count >= 2 else {
            return vectors.map { Self.project(vector: $0, seed: seed) }
        }
        let zero = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
        var out = [Fingerprint256](repeating: zero, count: vectors.count)

        // Indices of the non-empty vectors, keyed by dimension. Empty vectors
        // are not grouped, so their slots keep the zero fingerprint.
        var indicesByDim: [Int: [Int]] = [:]
        for (i, vector) in vectors.enumerated() where !vector.isEmpty {
            indicesByDim[vector.count, default: []].append(i)
        }

        // Dimensions are visited in ascending order so the kernel calls and
        // the plane-cache traffic repeat in the same order on every run.
        // Dictionary iteration order is randomized per process. The output
        // would not differ either way, but the call sequence should not
        // depend on it.
        for (dim, indices) in indicesByDim.sorted(by: { $0.key < $1.key }) {
            let group = indices.map { vectors[$0] }
            // One planes lookup per group per call. The cache is cleared
            // wholesale past `cacheLimit`, so a batch with more distinct
            // dimensions than that regenerates planes on repeated calls.
            // Results are unaffected; only the cost changes.
            let planes = cachedPlanes(seed: seed, dim: dim)
            let projected = Self.dispatchKernel.floatSimHashProjectBatch(
                vectors: group, planes: planes)
            for (slot, i) in indices.enumerated() {
                out[i] = projected[slot]
            }
        }
        return out
    }

    /// The plane set for (`seed`, `dim`), generated once and reused.
    ///
    /// Generating it draws 256 x `dim` SplitMix64 values (about half a million
    /// for a 2048-dimension Random Indexing vector) and costs more than the
    /// projection it feeds, so a per-call rebuild dominated whole-estate
    /// re-embeds. The planes are a pure function of (seed, dim), so a cached
    /// copy is bit-identical to a fresh one. Real callers use one or two
    /// (seed, dim) pairs; the cache is dropped wholesale past `cacheLimit`
    /// so a caller sweeping many dimensions cannot grow it without bound.
    private static func cachedPlanes(seed: UInt64, dim: Int) -> FloatSimHashPlanes {
        let key = PlaneKey(seed: seed, dim: dim)
        if let hit = planeCache.withLock({ $0[key] }) { return hit }
        let fresh = planes(seed: seed, dim: dim)
        planeCache.withLock { cache in
            if cache.count >= cacheLimit { cache.removeAll() }
            cache[key] = fresh
        }
        return fresh
    }

    private struct PlaneKey: Hashable { let seed: UInt64; let dim: Int }
    private static let cacheLimit = 8
    private static let planeCache = Mutex<[PlaneKey: FloatSimHashPlanes]>([:])

    /// The platform kernel, selected once and reused. On arm64 the selection
    /// is `SimdKernel`. It overrides `floatSimHashProjectBatch`, the op
    /// `projectBatch` uses, and does not override `floatSimHashProject`, so
    /// `project` runs the scalar reference. Below the SIMD batch crossover of
    /// four vectors, the batch op maps the single op, so a small group also
    /// runs the scalar reference.
    private static let dispatchKernel: any SubstrateKernel =
        PortableKernel.kernelForCurrentPlatform()
}
