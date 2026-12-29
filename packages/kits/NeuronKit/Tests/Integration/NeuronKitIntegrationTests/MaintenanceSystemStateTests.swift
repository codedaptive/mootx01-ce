import Foundation
import GeniusLocusKit
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite("Maintenance system-state proposals", .serialized)
struct MaintenanceSystemStateTests {
    @Test func sinkFilesAuditIntegrityAlertThroughGLKSystemState() async throws {
        try await withWarmSharedEstateLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let owner = OwnerCredentials(ownerIdentifier: "maintenance-system-state")
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            let kit = GeniusLocusKit()
            let handle = try await kit.open(storage: storage, owner: owner, now: now)
            let sink = EstateMaintenanceSink(handle: handle, kit: kit)
            do {
                try await sink.propose(ProposeFrame(
                    target: "audit-break-1699999999000", kind: .other("audit_integrity"),
                    justification: "maintenance: audit chain integrity violation"),
                    now: now)
            } catch {
                Issue.record("An audit-integrity alert must be filed, not refused: \(error)")
                try await kit.close(handle)
                return
            }
            let proposals = try await kit.recallProposals(handle)
                .filter { $0.targetRowID == "audit-break-1699999999000" }
            #expect(proposals.count == 1)
            let proposal = try #require(proposals.first)
            #expect(proposal.state == .pending)
            #expect(proposal.proposalKind == .newTunnel)
            #expect(proposal.targetObjectType == .systemState)
            #expect(proposal.confirmationSource == .human)
            #expect(proposal.generatedByClass == .dreamingDaemon)
            #expect(proposal.confidenceBucket == .high)
            #expect(proposal.latticeAnchor.udcCode == "005")
            try await kit.close(handle)
        }
    }

    @Test func referenceDriftCycleCompletesAndFilesThroughGLK() async throws {
        try await withWarmSharedEstateLock {
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let owner = OwnerCredentials(ownerIdentifier: "maintenance-reference-drift")
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            let store = try await DrawerStore(storage: storage, now: now)
            try await store.addLearnedReference(LearnedReference(
                id: "drifted-reference", sourceCatalogID: "", handle: "https://example.invalid/reference",
                latticeAnchor: .udc("000"), operationalBitmap: 1024, addedBy: "integration", filedAt: now))
            let kit = GeniusLocusKit()
            let handle = try await kit.open(storage: storage, owner: owner, now: now)
            let daemon = MaintenanceDaemon(
                reader: EstateMaintenanceReader(handle: handle, kit: kit),
                sink: EstateMaintenanceSink(handle: handle, kit: kit),
                policyStore: InMemoryMaintenancePolicyStore())
            let report: MaintenanceCycleReport
            do {
                report = try await daemon.triggerMaintenanceCycle(now: now)
            } catch {
                Issue.record("A reference-drift cycle must complete, not fail: \(error)")
                try await kit.close(handle)
                return
            }
            #expect(report.proposalsEmitted.count == 1)
            let frame = try #require(report.proposalsEmitted.first)
            #expect(frame.target == "drifted-reference")
            #expect(frame.kind == .byReferenceDrift)
            #expect(try await kit.readDiaryEntries(in: handle, agentName: "maintenance-daemon", now: now).count == 1)
            let proposals = try await kit.recallProposals(handle).filter { $0.targetRowID == "drifted-reference" }
            #expect(proposals.count == 1)
            let proposal = try #require(proposals.first)
            #expect(proposal.id == "maintenance-1700000000000-drifted-reference")
            #expect(proposal.state == .pending)
            #expect(proposal.proposalKind == .newTunnel)
            #expect(proposal.targetObjectType == .systemState)
            #expect(proposal.confirmationSource == .human)
            #expect(proposal.generatedByClass == .dreamingDaemon)
            #expect(proposal.confidenceBucket == .high)
            #expect(proposal.latticeAnchor.udcCode == "005")
            #expect(proposal.filedAt == now)
            try await kit.close(handle)
        }
    }

    // GLK's quiesced refusal reaches the real sink as a throw and writes nothing; the same frame files once the estate is live.
    @Test func sinkRefusesOnQuiescedEstateAndFilesOnceLive() async throws {
        try await withWarmSharedEstateLock {
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let owner = OwnerCredentials(ownerIdentifier: "maintenance-quiesced-sink")
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            let kit = GeniusLocusKit()
            let quiesced = try await kit.open(storage: storage, owner: owner, now: now)
            let drawer = try await kit.capture(quiesced, CaptureFrame(
                content: "A quiesced estate refuses maintenance proposals.",
                channel: .typed, room: "maintenance-quiesced-sink", latticeAnchor: .udc("000"),
                addedBy: "integration", embeddingModelID: "no-embedding"), now: now)
            let frame = ProposeFrame(
                target: drawer.id, kind: .mutateCandidate, justification: "maintenance: decay candidate")
            try await kit.quiesce(quiesced)
            await #expect(throws: (any Error).self) {
                try await EstateMaintenanceSink(handle: quiesced, kit: kit).propose(frame, now: now)
            }
            // A quiesced estate refuses reads too, so the rows are read once it is live again.
            try await kit.close(quiesced)
            let live = try await kit.open(storage: storage, owner: owner, now: now)
            #expect(try await kit.recallProposals(live).filter { $0.targetRowID == drawer.id }.isEmpty)
            try await EstateMaintenanceSink(handle: live, kit: kit).propose(frame, now: now)
            #expect(try await kit.recallProposals(live).filter { $0.targetRowID == drawer.id }.count == 1)
            try await kit.close(live)
        }
    }
}
