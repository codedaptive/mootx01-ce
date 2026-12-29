// MatrixTier.swift
//
// The matrix tier holds the F, C, O, and T population-statistic
// family per substrate mathematics §8 and engineering cookbook §6.
// Counts accumulate incrementally on the capture path; a full rebuild
// replays the unified audit log and produces the same state.
//
// Mathematical references:
//   substrate-mathematics §8     F, C, O, T definitions; decay; NMF
//   cookbook §6.1                F: field-presence dense count
//   cookbook §6.2                C: derived correlation F / N_rows
//   cookbook §6.3                O: sparse co-occurrence (CSR-shaped)
//   cookbook §6.4                T: sparse temporal causality, log-spaced lag
//   cookbook §6.8                Lazy multiplicative decay per matrix half-life
//
// Persistence is a separate concern handled by `MatrixRecordStore`;
// `MatrixTier` is the in-memory value snapshot fed by the capture path
// and the rebuild pass.
//
// Coordinate model. Fields are identified by their `fieldPath` string
// (the same string `UnifiedAuditEntry.fieldPath` carries). Values are
// the `UnifiedAuditValue` payload. F is keyed by (fieldPath,
// bitPosition) over `.bitmap` payloads; non-bitmap fieldPath/value
// pairs feed only O and T. This mirrors the cookbook's two-axis split:
// the bitmap fingerprint contributes to F and C; arbitrary
// field-value pairs contribute to O and T.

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

// MARK: - Matrix tier

/// In-memory snapshot of the matrix tier for one estate.
public struct MatrixTier: Sendable, Equatable, Codable {

    /// F[field, bit] — dense count of rows where the bit is set in
    /// `fieldPath`'s bitmap value. Held as a sparse map so estates that
    /// never set most bits do not reserve a dense grid up front.
    public internal(set) var fieldPresence: [MatrixFieldCell: Int64]

    /// O[(i, v_i), (j, v_j)] — symmetric sparse co-occurrence counts.
    public internal(set) var coOccurrence: [MatrixCoOccurKey: Int64]

    /// T[source, target, lag] — directional sparse temporal causality.
    public internal(set) var temporalCausality: [MatrixTemporalKey: Int64]

    /// Live, non-tombstoned row count. C is derived from F and this
    /// scalar (cookbook §6.2). Held alongside the matrices so callers
    /// reading correlation never need to consult the projection.
    public internal(set) var liveRowCount: Int64

    /// Last HLC seen by the tier. Used by the snapshot watermark.
    public internal(set) var lastHLC: HLC

    /// HLC of the last audit entry processed by `rebuildTemporal`.
    ///
    /// The hourly TemporalCausalitySignal uses this watermark to
    /// process only entries that arrived since the last T-population
    /// pass, avoiding redundant reprocessing of the full log.
    /// Initialized to `.zero` (no pass has run yet) and advanced by
    /// every `rebuildTemporal(from:)` call.
    ///
    /// A snapshot without this field decodes to `.zero`; see `init(from:)`.
    public internal(set) var temporalWatermarkHLC: HLC

    /// DECAYED O projection (§8.13): per-pair Σ exp(−age·ln2/τ_O), τ_O = §6.8
    /// co-activation 60d, age from each contributing bundle's capture HLC (the
    /// same clock `rebuild` keys O on) to `decayedAsOfMs`. Recomputed in full on
    /// every maintenance pass. Exp-factor composition is not fp-associative, so
    /// an incremental merge cannot equal a full recompute bit-for-bit. The full
    /// pass is O(log) and keeps the result deterministic. Arm surface only: the
    /// count matrices remain the canonical scoring input.
    public internal(set) var coOccurrenceDecayed: [MatrixCoOccurKey: Double]

    /// DECAYED T projection (§8.13): fold-weighted pairs at τ_T = 30d,
    /// age from each pair's NEWER entry (its observation moment) on the
    /// same substituted event-time clock `rebuildTemporal` uses. Same
    /// full-recompute discipline as `coOccurrenceDecayed`.
    public internal(set) var temporalCausalityDecayed: [MatrixTemporalKey: Double]

    /// The decay clock (epoch ms) the projections were computed at; 0 =
    /// never computed (both maps empty). Encoded only when non-zero, so
    /// never-decayed tiers keep a stable byte shape.
    public internal(set) var decayedAsOfMs: Int64

    /// Log-spaced lag bucket boundaries in minutes (cookbook §6.4).
    /// Mirrors the canonical `TemporalCausalityFold.lagBuckets` for callers
    /// that use this name.
    public static let lagBuckets: [Int] = [1, 2, 4, 8, 16, 32, 64, 128]

    /// Window cap for T — pairs whose time delta exceeds 256 minutes are
    /// ignored, per cookbook §6.4.
    public static let temporalWindowMinutes: Int = 256

    public init() {
        self.fieldPresence = [:]
        self.coOccurrence = [:]
        self.temporalCausality = [:]
        self.liveRowCount = 0
        self.lastHLC = .zero
        self.temporalWatermarkHLC = .zero
        self.coOccurrenceDecayed = [:]
        self.temporalCausalityDecayed = [:]
        self.decayedAsOfMs = 0
    }

    // MARK: - Codable (backward-compatible)
    //
    // Fields a snapshot may lack decode with `decodeIfPresent` and a default.
    // Synthesized Codable would throw `keyNotFound` for snapshots that lack them.

    public enum CodingKeys: String, CodingKey {
        case fieldPresence
        case coOccurrence
        case temporalCausality
        case liveRowCount
        case lastHLC
        case temporalWatermarkHLC
        case coOccurrenceDecayed
        case temporalCausalityDecayed
        case decayedAsOfMs
    }
}
