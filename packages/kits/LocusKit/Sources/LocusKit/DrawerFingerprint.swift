// DrawerFingerprint.swift
//
// Derives a drawer's 256-bit structural fingerprint, the estate's
// coordinate system for structural similarity (cookbook section 3).
// This is the LocusKit glue over SubstrateTypes' SimHash machinery.
// Fingerprint pruning (spec section 7.9.4 step 1) uses `ContainerFingerprint`
// aggregates. Those are OR-reductions of each container's bitmap triples, not of
// these per-drawer fingerprints. `Estate.liveRows` applies them through
// `BitmapEvaluator`.
//
// A fingerprint is four 64-bit SimHash blocks, each a projection of one
// facet of the row through a hyperplane family:
//
//   block 0  bitmap-LSH      the 192-bit adjective/operational/
//                            provenance bitmap triple
//   block 1  lattice-LSH     UDC prefix, Q-ID direct, Q-ID closure
//   block 2  lineage+temporal lineage hash, capture week, and the
//                            posture fields
//   block 3  channel+source  channel, source type, capture channel,
//                            sensitivity, estate hash
//
// The families come from EstateFingerprintFamilies, which derives four
// independent seeds from the estate UUID per
// deterministic fingerprint seed derivation. Determinism is the
// contract: two rows with identical fields, even on independently
// started replicas of one estate, produce bit-identical fingerprints.
//
// Cross-noun compatibility (invariant I-17): a drawer does not carry
// the AmbientSample-specific facets (defer pattern, completion bucket,
// behavioral recency, stream-source bitset). Those sub-fields take the
// deterministic null value zero, which keeps Hamming distance
// well-defined across noun types.
//
// The lattice block's taxonomic-closure facet (qidClosureHash) is populated
// when a drawer carries a wikidataQID with P31/P279 ancestors in the pinned
// Q-ID closure snapshot: the block hashes the FNV.hash16 of the sorted-numeric,
// "|"-joined ancestor list. A drawer with no QID or no ancestors falls back to
// the deterministic null zero, identical to the cross-noun null above.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes
// LatticeLib.QIDClosure supplies the pinned transitive P31/P279 ancestor
// closure of a drawer's wikidataQID for the lattice-block qidClosureHash.
import LatticeLib

// MARK: - FNV-1a (consumed from SubstrateTypes)
//
// FNV-1a is a SubstrateTypes public atomic (I-25). DrawerFingerprint consumes
// `FNV.hash64` and `FNV.hash16` by name.
//
// The families themselves are `EstateFingerprintFamilies`
// (EstateFingerprintFamilies.swift).

// MARK: - Drawer derivation

/// Reference epoch for the capture-week bucket: 2020-01-01 00:00 UTC.
private let captureWeekEpoch: TimeInterval = 1_577_836_800

extension EstateFingerprintFamilies {

    /// Derive the structural fingerprint of a drawer.
    public func fingerprint(of drawer: Drawer) -> Fingerprint256 {
        let bitmapInput = SimHashInput.bitmap(
            adjective:   UInt64(bitPattern: drawer.adjectiveBitmap),
            operational: UInt64(bitPattern: drawer.operationalBitmap),
            provenance:  UInt64(bitPattern: drawer.provenance))

        // qidClosureHash: FNV.hash16 over the drawer's transitive P31/P279
        // ancestor closure (LatticeLib.QIDClosure, the pinned Wikidata
        // snapshot), sorted-numeric and "|"-joined, the same substrate primitive
        // `qidDirectHash` uses. The block-1 closure slot is 32 bits wide (cookbook
        // §3.3, bits 32–63); the 16-bit fold is zero-extended into it via
        // UInt32(...). The Rust port (drawer_fingerprint.rs) builds the same
        // representation: the same closure, the same "|"-join, the same FNV.hash16,
        // and the same zero-extension, so a drawer fingerprints identically in both
        // ports. A drawer with no QID or no ancestors → empty closure → null hash 0,
        // the deterministic cross-noun null for those rows.
        let qidClosureAncestors = QIDClosure.ancestors(of: drawer.wikidataQID ?? "")
        let qidClosureHash: UInt32 = qidClosureAncestors.isEmpty
            ? 0
            : UInt32(FNV.hash16(qidClosureAncestors.joined(separator: "|")))
        let latticeInput = SimHashInput.lattice(
            udcPrefixHash: Self.udcPrefixHash(drawer.udcCode),
            qidDirectHash: FNV.hash16(drawer.wikidataQID ?? ""),
            qidClosureHash: qidClosureHash)

        let lineageTemporalInput = SimHashInput.lineageTemporal(
            lineageHash: FNV.hash16(drawer.lineageID.uuidString),
            captureWeekBucket: Self.captureWeekBucket(drawer.eventTime),
            deferPatternHash: 0,      // drawers carry no defer pattern; null (I-17)
            completionBucket: 0,      // drawers carry no completion gradient; null (I-17)
            behavioralRecency: 0)     // drawers carry no recency vector; null (I-17)

        let channelSourceInput = SimHashInput.channelSource(
            channel:        UInt8(truncatingIfNeeded: drawer.channel.rawValue),
            sourceType:     UInt8(truncatingIfNeeded: drawer.sourceType.rawValue),
            captureChannel: UInt8(truncatingIfNeeded: drawer.captureChannel.rawValue),
            sensitivity:    UInt8(truncatingIfNeeded: drawer.sensitivity.rawValue),
            estateUUIDHash: estateUUIDByte,
            streamSourceBitset: 0)    // non-AmbientSample noun; null (I-17)

        return SimHash.fingerprint(
            bitmapInput: bitmapInput,
            latticeInput: latticeInput,
            lineageTemporalInput: lineageTemporalInput,
            channelSourceInput: channelSourceInput,
            families: families)
    }

    /// The capture-week bucket: whole weeks from the 2020 epoch to the
    /// event time, modulo 256. Times before the epoch bucket at zero.
    ///
    /// Keys off `eventTime`, not `filedAt`. For bulk historical
    /// ingest the two differ: `filedAt` is the ingest instant, `eventTime`
    /// is the original authorship date, and the temporal coordinate must
    /// reflect when the content happened in the world — so a four-year-old
    /// document imported today buckets to its real week, not "today".
    static func captureWeekBucket(_ eventTime: Date) -> UInt8 {
        let seconds = eventTime.timeIntervalSince1970 - captureWeekEpoch
        guard seconds > 0 else { return 0 }
        let weeks = Int(seconds / (7 * 86_400))
        return UInt8(truncatingIfNeeded: weeks % 256)
    }

    /// The UDC prefix hash: FNV-1a (16 bits) of the first four digits of
    /// the UDC code, with non-digit separators stripped. "613.71" keys
    /// on "6137".
    static func udcPrefixHash(_ udcCode: String) -> UInt16 {
        let digits = String(udcCode.filter { $0.isNumber }.prefix(4))
        return FNV.hash16(digits)
    }
}
