// MatrixTier+RecordInit.swift
//
// Reconstitutes a stored record generation. The matrix tier and its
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
    /// Reconstitute a verified record generation without a serialization round trip.
    package init(fieldPresence: [MatrixFieldCell: Int64],
                 coOccurrence: [MatrixCoOccurKey: Int64],
                 temporalCausality: [MatrixTemporalKey: Int64],
                 liveRowCount: Int64, lastHLC: HLC, temporalWatermarkHLC: HLC,
                 coOccurrenceDecayed: [MatrixCoOccurKey: Double],
                 temporalCausalityDecayed: [MatrixTemporalKey: Double],
                 decayedAsOfMs: Int64) {
        self.fieldPresence = fieldPresence
        self.coOccurrence = coOccurrence
        self.temporalCausality = temporalCausality
        self.liveRowCount = liveRowCount
        self.lastHLC = lastHLC
        self.temporalWatermarkHLC = temporalWatermarkHLC
        self.coOccurrenceDecayed = coOccurrenceDecayed
        self.temporalCausalityDecayed = temporalCausalityDecayed
        self.decayedAsOfMs = decayedAsOfMs
    }
}
