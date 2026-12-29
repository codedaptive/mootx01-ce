// MatrixTier+applyCapture.swift
//
// The incremental F/O capture update. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated implementations of every
// primitive listed in docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    // MARK: Incremental update

    /// Apply one captured row's fingerprint. `bitmapFields` carries
    /// each `(fieldPath, bitmap)` pair the row contributes; the F
    /// matrix is updated for every set bit, and the O matrix is updated
    /// for every (field-i, field-j) pair where both fingerprints are
    /// non-zero. `valueFields` carries non-bitmap (fieldPath, value)
    /// payloads that feed O directly without bit decomposition.
    ///
    /// Capture and expunge use the same code path with opposite sign:
    /// `delta = +1` on capture, `-1` on expunge-of-active-row.
    public mutating func applyCapture(
        bitmapFields: [(String, UInt64)],
        valueFields: [MatrixValueCoord] = [],
        hlc: HLC,
        delta: Int64 = 1
    ) {
        for (path, bitmap) in bitmapFields {
            var b = bitmap
            while b != 0 {
                // Bit-twiddling instead of a 0..<64 loop: the matrix tier is on
                // the capture path and most bitmaps are mostly-zero (cookbook
                // §3.8 fingerprint density).
                let bitPos = b.trailingZeroBitCount
                let cell = MatrixFieldCell(fieldPath: path,
                                           bitPosition: bitPos)
                addF(cell: cell, delta: delta)
                b &= b &- 1
            }
        }

        // O: co-occurrence over the row's (field, value) coordinates. The
        // derivation is shared with the decayed projection so the two cannot
        // disagree about what a bundle contributes.
        let coords = Self.coOccurrenceCoords(
            bitmapFields: bitmapFields, valueFields: valueFields)

        if coords.count >= 2 {
            for i in 0..<(coords.count - 1) {
                for j in (i + 1)..<coords.count {
                    let key = MatrixCoOccurKey(coords[i], coords[j])
                    addO(key: key, delta: delta)
                }
            }
        }

        liveRowCount = max(0, liveRowCount + delta)
        if hlc > lastHLC { lastHLC = hlc }
    }

    // MARK: - Private update helpers

    private mutating func addF(cell: MatrixFieldCell, delta: Int64) {
        let next = (fieldPresence[cell] ?? 0) + delta
        if next > 0 {
            fieldPresence[cell] = next
        } else {
            fieldPresence.removeValue(forKey: cell)
        }
    }

    private mutating func addO(key: MatrixCoOccurKey, delta: Int64) {
        let next = (coOccurrence[key] ?? 0) + delta
        if next > 0 {
            coOccurrence[key] = next
        } else {
            coOccurrence.removeValue(forKey: key)
        }
    }
}
