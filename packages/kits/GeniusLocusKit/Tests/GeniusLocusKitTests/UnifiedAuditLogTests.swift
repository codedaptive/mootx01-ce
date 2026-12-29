// UnifiedAuditLogTests.swift
//
// Verifies the unified audit log's CRDT properties
// (convergence under set union, deterministic projection), the
// asOf reconstruction across both tiers, and the rebuild-from-audit
// recovery path. Cross-tier scenarios interleave entries from
// `.locus` and `.rag` tiers so each test exercises the unification
// the log provides.

import Testing
import SubstrateTypes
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
@testable import GeniusLocusKit

@Suite("Unified audit log")
struct UnifiedAuditLogTests {

    // MARK: - Helpers

    let rowA = UUID(uuidString: "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")!
    let rowB = UUID(uuidString: "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb")!

    func makeEntry(tier: AuditTier,
                            time: Int64,
                            row: UUID,
                            field: String,
                            value: UnifiedAuditValue,
                            verb: UnifiedAuditVerb = .capture) -> UnifiedAuditEntry {
        return UnifiedAuditEntry(
            tier: tier,
            hlc: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
            verb: verb,
            rowID: row,
            fieldPath: field,
            beforeValue: .null,
            afterValue: value
        )
    }

    func makeEntry(tier: AuditTier,
                            hlc: HLC,
                            row: UUID,
                            field: String,
                            value: UnifiedAuditValue,
                            verb: UnifiedAuditVerb = .capture) -> UnifiedAuditEntry {
        return UnifiedAuditEntry(
            tier: tier,
            hlc: hlc,
            verb: verb,
            rowID: row,
            fieldPath: field,
            beforeValue: .null,
            afterValue: value
        )
    }
}
