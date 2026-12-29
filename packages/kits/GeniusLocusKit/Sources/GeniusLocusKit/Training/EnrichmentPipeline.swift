// EnrichmentPipeline.swift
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
import SubstrateTypes

// MARK: - Pipeline

/// The enrichment pipeline. A value type because there is no
/// per-pipeline state — the watermark is held by the caller (the
/// training daemon) so the same pipeline can be reused across estates
/// or across daemon instances without entanglement.
public struct EnrichmentPipeline: Sendable, Equatable {

    public init() {}

    // MARK: Refactorize

    /// Recompute the NMF latent factors over the supplied dense
    /// co-occurrence matrix. Out-of-band by design — the daemon's
    /// tick path does not call this; consumers that want refreshed
    /// loadings call it on their own schedule (cookbook says weekly).
    ///
    /// Delegates to `MatrixNMF.factorize`, which delegates to the
    /// canonical substrate `NMFAlternatingLeastSquares` (Float32, RMS
    /// error). Keeping callers pointed at this entry-point isolates them
    /// from substrate delegation details.
    public func refactorize(
        oDense: [Double],
        rows: Int,
        cols: Int,
        k: Int,
        seed: UInt64 = 0xDEADBEEFCAFEBABE
    ) -> MatrixNMFFactorization {
        MatrixNMF.factorize(
            o: oDense, rows: rows, cols: cols, k: k, seed: seed
        )
    }
}
