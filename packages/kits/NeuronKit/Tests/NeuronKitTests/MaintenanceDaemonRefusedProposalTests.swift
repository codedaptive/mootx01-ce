// MaintenanceDaemonRefusedProposalTests.swift
//
// Tests that a Q-ID enrichment proposal the sink refuses leaves the drawer's
// enrichment status unflipped until a later cycle persists the proposal.
// Uses the seam fakes and builders of MaintenanceDaemonTests.swift
// (`FakeMaintenanceReader`, `SinkError`, `maintenanceT0`, `cleanAuditLog`).

import Testing
import Foundation
import EideticLib
import SubstrateTypes
import GeniusLocusKit
@testable import NeuronKit

/// A sink that refuses every `.enrichment` frame while `refuseEnrichment` is
/// set, and records every status write. Proves the Q-ID unresolved path flips
/// enrichment status only after its proposal was persisted.
private actor RefusingEnrichmentSink: MaintenanceProposalSink {
    private(set) var enrichmentUpdates: [(rowID: RowID, newProvenance: Int64)] = []
    private var refuseEnrichment = true

    func acceptEnrichment() { refuseEnrichment = false }
    func propose(_ frame: ProposeFrame, now: Date) async throws {
        if refuseEnrichment && frame.kind == .enrichment { throw SinkError() }
    }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws {
        enrichmentUpdates.append((rowID: rowID, newProvenance: newProvenance))
    }
}

@Suite("Maintenance daemon refused proposals")
struct MaintenanceDaemonRefusedProposalTests {

    @Test("Q-ID completion: a refused enrichment proposal leaves the status unflipped and the drawer pending")
    func qidRefusedEnrichmentProposalDoesNotFlipStatus() async throws {
        try await withSharedIntellectusLock {
            // Unresolved drawer (lookup returns no Q-ID). Cycle 1: the sink
            // refuses the enrichment proposal, so the status write must not
            // happen and the drawer counts as still pending. Cycle 2: the sink
            // accepts, so the proposal lands and bits 36-41 become 4.
            let pending = Drawer(
                id: "qid-refused",
                content: "",
                parentNodeId: "test-room-node",
                addedBy: "test",
                filedAt: maintenanceT0,
                embeddingModelID: "",
                tombstonedAt: nil,
                provenance: 1 << 36,
                adjectiveBitmap: 0
            )
            let sink = RefusingEnrichmentSink()
            let d = MaintenanceDaemon(
                reader: FakeMaintenanceReader(auditLog: cleanAuditLog(), qidPending: [pending]),
                sink: sink,
                policyStore: InMemoryMaintenancePolicyStore(),
                performanceHealthDuty: nil,
                anchorLookup: { _ in Anchor(code: "", wikidataQID: nil, confidence: 0, dataVersion: "test") }
            )

            let refused = try await d.triggerMaintenanceCycle(now: maintenanceT0)
            #expect(refused.qidStillPending == 1)
            #expect(refused.qidProposed == 0)
            #expect(await sink.enrichmentUpdates.isEmpty)

            await sink.acceptEnrichment()
            let accepted = try await d.triggerMaintenanceCycle(now: maintenanceT0.addingTimeInterval(60))
            #expect(accepted.qidProposed == 1)
            #expect(accepted.qidStillPending == 0)
            let updates = await sink.enrichmentUpdates
            #expect(updates.count == 1)
            #expect(updates.first?.rowID == "qid-refused")
            #expect(((updates.first?.newProvenance ?? 0) & (0x3F << 36)) == 4 << 36)
        }
    }
}
