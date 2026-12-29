// BruteForceIndex.swift
//
// The binary brute-force dense index and the conformance oracle.
//
// This is the reference implementation against which MIH is gated. It performs an exact linear scan over a ResidentVectorArray,
// delegating ALL Hamming arithmetic to EngramLib (which routes through
// SubstrateKernel) per I-7 (arch spec §3.1, §3.4):
//
//   "SynapseKit performs NO Hamming math itself — route the distance/top-k
//    through the substrate kernel (EngramLib.findNearest /
//    SubstrateTypes HammingNN), which is already four-way conformance-gated."
//   (HammingNN lives in SubstrateKernel, not SubstrateTypes.)
//
// What this index does: it calls EngramLib.distances (which routes to
// SubstrateKernel.hammingDistanceBatch) for every distance and orders the
// hits itself by the SPEC B-6 rule (distance, content hash, record key).
// It does not call EngramLib.findNearest or SubstrateKernel's HammingNN,
// whose tie-break is row ID and so cannot reproduce B-6.
//
// This invariant is what makes the binary lane's determinism boundary
// "bit-identical four-way." No Hamming arithmetic appears in its files.
// All XOR/popcount is inside EngramLib → SubstrateKernel.
//
// Deterministic ordering (arch spec §6, SPEC B-6):
//   distance ASC, then vecHash ASC (content hash), then the full
//   VectorRecordKey ASC.
// This total order matches a brute-force linear scan + sort, which is
// exactly why MIH is gated against this output.
//
// Model-partition scan: when the caller supplies a MetadataFilter with a
// modelID, the scan walks only that model's runs from the array's run table.
// The array lays each model's slots out together, so those runs hold that
// model's slots and no other model's. Full scan is used when no filter is
// present.
//
// Thread-safety: BruteForceIndex is an actor. All mutation (build, add,
// remove) and reads (search) are serialised through the actor boundary.

import Foundation
import MootProductIdentity
import EngramLib
import OSLog

/// The binary brute-force dense index. Exact Hamming top-k over a
/// ResidentVectorArray. **The conformance oracle**: MIH and all other
/// binary indexes are gated against this output.
///
/// `.binary(.hamming)` and `.binary(.jaccard)` are supported. Float metrics
/// receive `SynapseKitError.invalidPayload` — they belong to the float engine.
///
/// All Hamming arithmetic is delegated to `EngramLib` (I-7 absolute).
/// Zero Hamming math in BruteForceIndex*.swift.
public actor BruteForceIndex: DenseIndex {

    // MARK: - State

    /// The index's own packed resident array. Replaced on each `build`;
    /// empty while the index follows a store's cell.
    var array: ResidentVectorArray

    /// The resident cell of a `ResidentArrayStore` this index reads instead of
    /// holding its own copy (`follow(_:)`). Holding no reference to the
    /// store's buffers between searches is what lets the store append in
    /// place; a `build`, `add` or `remove` ends the following and the index
    /// works on its own array again.
    var followed: ResidentArrayCell?

    /// The cell generation `liveSlotsByItem` was derived under, compared on
    /// each keyed lookup while following: the store appends and tombstones
    /// behind the index's back, so a map built under an older generation no
    /// longer names the live slots.
    var slotMapGeneration: UInt64 = 0

    /// Live slots by `itemID`, built on first keyed lookup after any
    /// wholesale replacement of `array` (`build(from:)`) and kept current by
    /// `add` and `remove`. A keyed removal or upsert then costs the item's
    /// own slots instead of a scan (and a copy-on-write of the whole array)
    /// per call; an item holds a handful of vectors, so each list is tiny.
    var liveSlotsByItem: [String: [Int]]?

    /// Number of times `liveSlotsByItem` was built from the array. Test
    /// instrumentation: N keyed removals against an unchanged array must
    /// cost one build, not N scans.
    var slotMapBuildCount = 0

    // MARK: - DenseIndex

    /// This is a brute-force index.
    public nonisolated let kind: IndexKind = .bruteForce

    // MARK: - Init

    /// Construct an empty brute-force index for the binary lane.
    ///
    /// The index accepts `add` calls immediately, or a `build(from:)` to
    /// replace the full array in one shot from a ResidentArrayStore.
    public init() {
        self.array = ResidentVectorArray.empty(kind: .binary, stride: 32)
    }
}
