// EnrichmentPassResult.swift
//
// The enrichment pipeline that feeds the matrix tier and learned weights from
// the unified audit log.
//
// Conceptual model (engineering cookbook §11 enrichment, §15 daemon
// schedule):
//
// The matrix tier is fed two ways. On the capture path each captured
// row updates F / O incrementally (cookbook §6.1 / §6.3). Out of band,
// the dreaming daemon (cookbook §6.4 / §6.9) walks the audit log to
// fold in temporal causality (T) and to recompute NMF loadings. The
// training daemon adopts the same out-of-band model: it picks up
// where it last left off, folds the new tail of the audit log into
// the matrices, and records a high-water mark so the next pass starts
// from there rather than replaying the whole log every tick.
//
// What the pipeline does NOT do:
//
//   - It does not introduce a new cognition store. Matrix updates
//     are applied through `MatrixTier.applyCapture` — the existing
//     public surface. The `calibration` parameter is
//     accepted for interface stability but `MatrixCalibrationRegistry.record`
//     is not called; the pipeline leaves the registry unchanged and
//     returns `calibrationObservationsRecorded: 0`. Calibration
//     extraction from the audit log is intentionally deferred.
//   - It does not run NMF on every pass. NMF latent-factor refresh
//     is a per-week task in the cookbook; the training daemon's
//     per-tick work is the cheap F / O fold. Latent factors are
//     recomputed only when the caller invokes
//     `EnrichmentPipeline.refactorize(...)` explicitly. The training
//     daemon's tick path does not call refactorize on its own.
//   - It does not modify the audit log (the log is the source of
//     truth per I-2 / I-20; the pipeline only reads it).
//
// Determinism. The pipeline's `run` entry point accepts a
// `highWaterMark: HLC` parameter; no `Date()` is read inside the
// pipeline, so identical inputs produce bit-equal output.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - Pass result

/// Outcome of one `EnrichmentPipeline.run(...)` pass. Reported back
/// to the daemon so the per-tick diagnostic emission can describe
/// what the pipeline did without re-deriving the numbers.
public struct EnrichmentPassResult: Sendable, Equatable, Codable {

    /// Number of state-changing audit entries the pass counted. Only
    /// verbs that advance matrix state — `capture`, `expunge`, `mutate`,
    /// `reanchor`, `withdraw` — increment this counter. Read-only verbs
    /// (`recall`, `propose`, `associate`, `learn`, `dreamCompact`, `migrate`)
    /// and federation/key-custody verbs (`grantIssued`, `grantRevoked`,
    /// `keyDecayed`, `physicalKeyDecayed`) are skipped without counting.
    public let transitionsConsidered: Int

    /// Number of distinct (fieldPath, bitPosition) cells whose F
    /// counts the pass advanced. Counted from the tier's
    /// `fieldPresence` map shape before vs after the pass.
    public let fCellsTouched: Int

    /// Number of distinct co-occurrence keys the pass advanced (O).
    public let oKeysTouched: Int

    /// Number of distinct temporal-causality keys the pass advanced
    /// (T). The pipeline does not derive T cells from the audit log
    /// directly (the cookbook leaves temporal causality to the dreaming
    /// daemon's lagged pair walk), so this field returns zero. Carried
    /// as a field so the diagnostic shape is stable across versions.
    public let tKeysTouched: Int

    /// Number of calibration observations the pass recorded across
    /// every model id. Always zero; the pipeline does not extract
    /// calibration observations from the audit log. The field is
    /// present so the Codable shape stays stable.
    public let calibrationObservationsRecorded: Int

    /// Highest HLC the pass actually consumed. Carried back to the
    /// caller as a watermark; passing it back on the next run lets
    /// the pipeline skip already-folded entries cheaply.
    public let highWaterMark: HLC

    public init(transitionsConsidered: Int,
                fCellsTouched: Int,
                oKeysTouched: Int,
                tKeysTouched: Int,
                calibrationObservationsRecorded: Int,
                highWaterMark: HLC) {
        self.transitionsConsidered = transitionsConsidered
        self.fCellsTouched = fCellsTouched
        self.oKeysTouched = oKeysTouched
        self.tKeysTouched = tKeysTouched
        self.calibrationObservationsRecorded = calibrationObservationsRecorded
        self.highWaterMark = highWaterMark
    }

    /// A "no-op" pass — used to describe a tick where the gate was
    /// closed and no enrichment work was attempted.
    public static let empty = EnrichmentPassResult(
        transitionsConsidered: 0,
        fCellsTouched: 0,
        oKeysTouched: 0,
        tKeysTouched: 0,
        calibrationObservationsRecorded: 0,
        highWaterMark: .zero
    )
}
