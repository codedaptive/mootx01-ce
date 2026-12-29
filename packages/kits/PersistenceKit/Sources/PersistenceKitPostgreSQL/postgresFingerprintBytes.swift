// postgresFingerprintBytes.swift
//
// The BYTEA form a Fingerprint256 binds as.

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
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

/// The BYTEA a fingerprint binds as (PERSISTENCEKIT_SPEC B-21): block0..block3,
/// each as 8 little-endian bytes, 32 bytes in all.
/// Pinned by Tests/Conformance/postgres_bind_values.tsv.
func postgresFingerprintBytes(_ fp: Fingerprint256) -> Data {
    var data = Data(capacity: 32)
    for block in [fp.block0, fp.block1, fp.block2, fp.block3] {
        withUnsafeBytes(of: block.littleEndian) { data.append(contentsOf: $0) }
    }
    return data
}
