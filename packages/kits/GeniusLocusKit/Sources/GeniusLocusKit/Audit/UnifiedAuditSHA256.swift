// UnifiedAuditSHA256.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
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

// MARK: - SHA-256
/// Content-hash facade for audit entries. Delegates to the canonical
/// `SHA256` (FIPS 180-4, NIST-vector gated) in SubstrateKernel.
enum UnifiedAuditSHA256 {
    static func hash(_ bytes: [UInt8]) -> [UInt8] {
        return SHA256.hash(bytes)
    }
}
