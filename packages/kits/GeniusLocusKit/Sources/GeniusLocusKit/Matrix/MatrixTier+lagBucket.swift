// MatrixTier+lagBucket.swift
//
// The T-matrix lag bucket. The matrix tier and its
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
    /// Log-spaced bucket index: 1, 2, 4, 8, ..., 128 minutes.
    /// Out-of-window inputs are rejected by the caller, `applyTemporalEvent`.
    ///
    /// Delegates to `TemporalCausalityFold.lagBucket(forMinutes:)` so the
    /// canonical implementation lives in SubstrateML, the single source of
    /// truth for conformance vectors.
    public static func lagBucket(forMinutes minutes: Int) -> Int {
        return TemporalCausalityFold.lagBucket(forMinutes: minutes)
    }
}
