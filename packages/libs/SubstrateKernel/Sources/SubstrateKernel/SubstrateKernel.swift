// SubstrateKernel.swift: the protocol every kernel implements.

import SubstrateTypes

/// All hot-path operations the substrate dispatches to a kernel.
/// Every kernel produces bit-identical output for the same inputs.
public protocol SubstrateKernel: Sendable {
    /// Identify the concrete kernel kind. Useful for runtime
    /// introspection (stress-test reporting, dispatcher tests,
    /// logging). Default returns `.scalar`; every concrete kernel
    /// overrides this.
    var kind: KernelKind { get }

    /// Population count of a single 64-bit word.
    func popcount64(_ x: UInt64) -> Int

    /// Hamming distance between two 256-bit fingerprints.
    func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int

    /// OR-reduce a slice of fingerprints. Identity element is zero;
    /// associative and commutative.
    func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256

    /// Top-k Hamming-NN scan: returns the k row indices with
    /// smallest Hamming distance to the probe, ranked by distance
    /// ascending (ties broken by row index ascending).
    func hammingTopK(probe: Fingerprint256,
                     candidates: [Fingerprint256],
                     k: Int) -> [(index: Int, distance: Int)]

    /// SimHash compute: each of the four 64-bit subhashes is projected
    /// through its own hyperplane family and sign-quantized per bit into
    /// one 64-bit block. The four blocks fill the Fingerprint256 in order;
    /// they are not OR-ed together.
    func simhashCompute(subhashes: [UInt64],
                        families: [HyperplaneFamily]) -> Fingerprint256

    // ----- Batched variants.
    //
    // Default impls (in SubstrateKernel+Defaults.swift) are loops over the
    // pair-at-a-time ops above, so trait extensions are non-
    // breaking and every conformer gets correct (if slow) batched
    // behavior for free. Performance backends override these to
    // amortize per-call overhead across a SIMD or GPU dispatch
    // unit.

    /// Hamming distance between `probe` and every candidate. Output
    /// is the same length as `candidates`, indexed identically.
    func hammingDistanceBatch(probe: Fingerprint256,
                              candidates: [Fingerprint256]) -> [Int]

    /// SimHash block over each input vector, all against the same
    /// hyperplane family. Output is the same length as `inputs`,
    /// indexed identically.
    func simhashBlockBatch(inputs: [[UInt64]],
                           family: HyperplaneFamily) -> [UInt64]

    /// OR-reduce each batch of fingerprints independently. Output
    /// is the same length as `batches`, indexed identically.
    func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256]

    /// Count-fold a slice of fingerprints into a count-vector: for
    /// each of the 256 bit positions, the number of members with that
    /// bit set, plus the member count. This is the bundle-algebra fold.
    /// The OR-reduce above is its degenerate case, saturating each count
    /// at one. The default implementation is the scalar reference;
    /// performance backends override with a vectorized vertical counter,
    /// gated against the reference by the kernel conformance harness.
    func countFold256(_ fingerprints: [Fingerprint256]) -> CountVector256

    /// Count-fold each batch independently. Output is the same length
    /// as `batches`, indexed identically.
    func countFoldBatch(batches: [[Fingerprint256]]) -> [CountVector256]

    /// Float-input SimHash projection: sign-quantize the dot product of
    /// `vector` against each of 256 ±1 hyperplanes carried by `planes` into a
    /// `Fingerprint256` (bit k set ⟺ ⟨vector, plane_k⟩ > 0). The float analog
    /// of `simhashCompute`; the dispatch home for `SubstrateML.FloatSimHash`
    /// (SUBSTRATEKERNEL_SPEC § 5.4). The planes are passed in as data — generated
    /// from a seed in SubstrateML — so the kernel does pure signed-sum-and-sign
    /// with no RNG. The default impl is the scalar reference. No backend in this package
    /// overrides this single-vector method; SimdKernel overrides `floatSimHashProjectBatch`.
    func floatSimHashProject(vector: [Float], planes: FloatSimHashPlanes) -> Fingerprint256

    /// Batch form of `floatSimHashProject`: one `Fingerprint256` per input vector, in input
    /// order, all projected against the same `planes`. Each non-empty vector must have
    /// `planes.dim` components; a mismatch is a precondition failure, as in the single form.
    /// An empty vector projects to `.zero`. The default impl maps the single-vector method.
    func floatSimHashProjectBatch(vectors: [[Float]], planes: FloatSimHashPlanes) -> [Fingerprint256]
}
