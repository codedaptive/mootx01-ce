// MatrixTier+Codable.swift
//
// The backward-compatible Codable form of the tier. The matrix tier and its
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
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        fieldPresence        = try c.decode([MatrixFieldCell: Int64].self, forKey: .fieldPresence)
        coOccurrence         = try c.decode([MatrixCoOccurKey: Int64].self, forKey: .coOccurrence)
        temporalCausality    = try c.decode([MatrixTemporalKey: Int64].self, forKey: .temporalCausality)
        liveRowCount         = try c.decode(Int64.self, forKey: .liveRowCount)
        lastHLC              = try c.decode(HLC.self, forKey: .lastHLC)
        // A missing key falls back to .zero, so snapshots without the field still decode.
        temporalWatermarkHLC = try c.decodeIfPresent(HLC.self, forKey: .temporalWatermarkHLC) ?? .zero
        // Decayed projections are optional on the wire. Missing keys decode
        // to the never-computed state.
        coOccurrenceDecayed = try c.decodeIfPresent(
            [MatrixCoOccurKey: Double].self, forKey: .coOccurrenceDecayed) ?? [:]
        temporalCausalityDecayed = try c.decodeIfPresent(
            [MatrixTemporalKey: Double].self, forKey: .temporalCausalityDecayed) ?? [:]
        decayedAsOfMs = try c.decodeIfPresent(Int64.self, forKey: .decayedAsOfMs) ?? 0
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(fieldPresence,         forKey: .fieldPresence)
        try c.encode(coOccurrence,          forKey: .coOccurrence)
        try c.encode(temporalCausality,     forKey: .temporalCausality)
        try c.encode(liveRowCount,          forKey: .liveRowCount)
        try c.encode(lastHLC,               forKey: .lastHLC)
        try c.encode(temporalWatermarkHLC,  forKey: .temporalWatermarkHLC)
        // Encode the decayed projections only when computed, so a never-decayed
        // tier keeps a stable byte shape. Schema-signature fixtures and
        // snapshot round trips depend on it.
        if decayedAsOfMs != 0 {
            try c.encode(coOccurrenceDecayed,      forKey: .coOccurrenceDecayed)
            try c.encode(temporalCausalityDecayed, forKey: .temporalCausalityDecayed)
            try c.encode(decayedAsOfMs,            forKey: .decayedAsOfMs)
        }
    }
}
