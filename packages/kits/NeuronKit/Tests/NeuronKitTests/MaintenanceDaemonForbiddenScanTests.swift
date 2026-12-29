// MaintenanceDaemonForbiddenScanTests.swift
//
// Tests the maintenance daemon's invariant I-3 forbidden-combination scan
// (secret sensitivity AND public exportability): the predicate over raw
// adjective bitmaps, and the cycle's one discipline-violation proposal per
// drawer with B-4 dedup on the next cycle. Uses `FakeMaintenanceReader`,
// `RecordingSink`, `maintenanceT0` and `cleanAuditLog` from MaintenanceDaemonTests.swift.

import Testing
import Foundation
import EideticLib
import SubstrateTypes
import GeniusLocusKit
@testable import NeuronKit

/// Adjective bitmap with state at bits 0–5, sensitivity at 6–11 and
/// exportability at 12–17 (cookbook §2.3); raws may be undeclared.
private func adjective(state: Int64 = 0, sensitivity: Int64, exportability: Int64) -> Int64 {
    state | sensitivity << 6 | exportability << 12
}

private func drawer(id: String, adjectiveBitmap: Int64) -> Drawer {
    Drawer(
        id: id, content: "content", parentNodeId: "test-room-node", addedBy: "test",
        filedAt: maintenanceT0, embeddingModelID: "", tombstonedAt: nil,
        provenance: 0, adjectiveBitmap: adjectiveBitmap)
}

@Suite("Maintenance daemon forbidden-combination scan (I-3)")
struct MaintenanceDaemonForbiddenScanTests {

    @Test("isForbiddenCombination: secret AND public only, undeclared sensitivity reads as secret",
          arguments: [
              (adjective(sensitivity: 48, exportability: 32), true),   // secret + public
              (adjective(sensitivity: 48, exportability: 0), false),   // secret + private
              (adjective(sensitivity: 0, exportability: 32), false),   // normal + public
              (adjective(sensitivity: 32, exportability: 32), false),  // restricted + public
              (adjective(sensitivity: 40, exportability: 32), true),   // undeclared 40 reads as secret
              (adjective(sensitivity: 48, exportability: 16), false),  // undeclared exportability reads private
          ])
    func isForbiddenCombination(bitmap: Int64, expected: Bool) {
        #expect(MaintenanceDaemon.isForbiddenCombination(drawer(id: "d", adjectiveBitmap: bitmap)) == expected)
    }

    @Test("The I-3 scan reaches a drawer outside the capped active read")
    func forbiddenScanReachesBeyondCappedRead() async throws {
        try await withSharedIntellectusLock {
            let sink = RecordingSink()
            let d = MaintenanceDaemon(
                reader: FakeMaintenanceReader(active: [], allActive: [
                    drawer(id: "d-1", adjectiveBitmap: adjective(sensitivity: 48, exportability: 32))
                ], auditLog: cleanAuditLog()),
                sink: sink, policyStore: InMemoryMaintenancePolicyStore(),
                performanceHealthDuty: nil,
                anchorLookup: { _ in Anchor(code: "", wikidataQID: nil, confidence: 0, dataVersion: "test") })
            _ = try await d.triggerMaintenanceCycle(now: maintenanceT0, categories: .tombstone)
            let filed = await sink.proposals
            #expect(filed.count == 1)
            #expect(filed.first?.target == "d-1")
            #expect(filed.first?.kind == .disciplineViolation)
        }
    }

    @Test("A cycle outside decay files one discipline violation per forbidden drawer, once (B-4)",
          arguments: [
              (adjective(state: 0, sensitivity: 48, exportability: 32), ["d-1"]),  // active
              (adjective(state: 3, sensitivity: 48, exportability: 32), ["d-1"]),  // accepted stays in the scan
              (adjective(state: 0, sensitivity: 48, exportability: 0), []),        // clean estate
          ])
    func forbiddenScanProposesOnce(bitmap: Int64, expectedTargets: [String]) async throws {
        try await withSharedIntellectusLock {
            let sink = RecordingSink()
            let d = MaintenanceDaemon(
                reader: FakeMaintenanceReader(
                    active: [drawer(id: "d-1", adjectiveBitmap: bitmap)], auditLog: cleanAuditLog()),
                sink: sink,
                policyStore: InMemoryMaintenancePolicyStore(),
                performanceHealthDuty: nil,
                anchorLookup: { _ in Anchor(code: "", wikidataQID: nil, confidence: 0, dataVersion: "test") })

            let first = try await d.triggerMaintenanceCycle(now: maintenanceT0, categories: .tombstone)
            let filed = await sink.proposals
            #expect(filed.map(\.target) == expectedTargets)
            #expect(filed.allSatisfy { $0.kind == .disciplineViolation })
            #expect(first.suppressedDuplicates == 0)

            let second = try await d.triggerMaintenanceCycle(
                now: maintenanceT0.addingTimeInterval(60), categories: .tombstone)
            #expect(await sink.proposals.count == expectedTargets.count)
            #expect(second.suppressedDuplicates == expectedTargets.count)
        }
    }
}
