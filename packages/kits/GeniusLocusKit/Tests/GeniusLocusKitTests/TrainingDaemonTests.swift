// TrainingDaemonTests.swift
//
// Coverage for the threshold gate, the enrichment
// pipeline, and the training daemon registered against the standing-signal
// scheduler.

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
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

@Suite("Training daemon")
struct TrainingDaemonTests {

    // MARK: - Fixtures

    /// Synthesize a unified-audit log of `n` capture entries. Each
    /// entry carries a `.bitmap` after-value so the enrichment pipeline
    /// has signal to fold into the matrix tier's F counts.
    func makeCaptureLog(
        count n: Int,
        startingAtMillis start: Int64 = 1_000
    ) -> UnifiedAuditLog {
        var log = UnifiedAuditLog()
        for i in 0..<n {
            let hlc = HLC(
                physicalTime: start + Int64(i),
                logicalCount: 0, nodeID: 1)
            let entry = UnifiedAuditEntry(
                tier: .locus, hlc: hlc,
                verb: .capture,
                rowID: UUID(),
                fieldPath: "tag_bits",
                beforeValue: .null,
                afterValue: .bitmap(UInt64(1) << (i % 8)))
            log.add(entry)
        }
        return log
    }

    /// Mix of state-changing and pure-read verbs. Only the five
    /// state-changing verbs feed the transition count.
    func makeMixedLog() -> (UnifiedAuditLog, transitions: Int) {
        var log = UnifiedAuditLog()
        let row = UUID()
        var t: Int64 = 1
        func add(verb: UnifiedAuditVerb, value: UnifiedAuditValue) {
            let hlc = HLC(physicalTime: t, logicalCount: 0, nodeID: 1)
            t += 1
            log.add(UnifiedAuditEntry(
                tier: .locus, hlc: hlc, verb: verb,
                rowID: row, fieldPath: "f",
                beforeValue: .null, afterValue: value))
        }
        // 5 state-changing verbs → transition count = 5
        add(verb: .capture,   value: .bitmap(0x01))
        add(verb: .mutate,    value: .bitmap(0x02))
        add(verb: .withdraw,  value: .null)
        add(verb: .expunge,   value: .null)
        add(verb: .reanchor,  value: .string("anchor-a"))
        // 6 read/derived verbs → ignored by the gate
        add(verb: .recall,        value: .null)
        add(verb: .propose,       value: .null)
        add(verb: .associate,     value: .null)
        add(verb: .learn,         value: .null)
        add(verb: .dreamCompact,  value: .null)
        add(verb: .migrate,       value: .null)
        return (log, 5)
    }

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
    }
}
