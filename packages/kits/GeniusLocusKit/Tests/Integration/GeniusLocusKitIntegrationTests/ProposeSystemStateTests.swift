import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Propose system state")
struct ProposeSystemStateTests {
    @Test(arguments: ["filed", "emptyID", "emptyTarget", "duplicate", "quiesced", "draining"])
    func proposeSystemState(caseName: String) async throws {
        let (kit, handle, estate, _) = try await makeKit(owner: "system-state-\(caseName)")
        let now = Date(timeIntervalSince1970: 1_773_500_966)
        let frame = SystemStateProposeFrame(
            id: "maintenance-1773500966535-0", target: "audit-break-alpha",
            kind: .disciplineViolation, justification: "audit chain broken")
        let drawersBefore = try await estate.allDrawers()
        var before: [LocusKit.Proposal] = []

        if caseName == "duplicate" {
            let first = try await kit.proposeSystemState(handle, frame, now: now)
            before = [first]
            #expect(try await estate.allProposals() == before)
        } else if caseName == "quiesced" {
            try await kit.quiesce(handle)
        } else if caseName == "draining" {
            await kit.forceMountState(.draining, for: handle)
        }

        if caseName == "filed" {
            let proposal = try await kit.proposeSystemState(handle, frame, now: now)
            #expect(proposal.id == "maintenance-1773500966535-0")
            #expect(proposal.targetRowID == "audit-break-alpha")
            #expect(proposal.justification == "audit chain broken")
            #expect(proposal.candidateState == 0)
            #expect(proposal.latticeAnchor == LatticeAnchor.udc("005"))
            #expect(proposal.adjectiveBitmap == 1)
            #expect(proposal.operationalBitmap == 536_871_303)
            #expect(proposal.provenanceBitmap == 0)
            #expect(proposal.filedAt == now)
            #expect(proposal.targetObjectType == .systemState)
            #expect(proposal.proposalKind == .recordObservation)
            #expect(proposal.confirmationSource == .human)
            #expect(proposal.generatedByClass == .dreamingDaemon)
            #expect(proposal.confidenceBucket == .high)
            #expect(proposal.state == .pending)
            let rows = try await estate.allProposals()
            #expect(rows.count == 1)
            #expect(rows.first { $0.id == "maintenance-1773500966535-0" } == proposal)
        } else if caseName == "quiesced" || caseName == "draining" {
            await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)) {
                try await kit.proposeSystemState(handle, frame, now: now)
            }
            #expect(try await estate.allProposals() == before)
        } else {
            let refused = SystemStateProposeFrame(
                id: caseName == "emptyID" ? "" : "maintenance-1773500966535-0",
                target: caseName == "emptyTarget" ? "" : "audit-break-beta",
                kind: .byReferenceDrift, justification: "different proposal")
            let error = await #expect(throws: VerbError.self) {
                try await kit.proposeSystemState(handle, refused, now: now)
            }
            if caseName == "duplicate" {
                if case .some(.underlyingStorageFailure(_, .duplicateKey, _)) = error {} else {
                    Issue.record("Expected duplicateKey underlyingStorageFailure")
                }
            } else if case .some(.underlyingEstateFailure) = error {} else {
                Issue.record("Expected underlyingEstateFailure")
            }
            #expect(try await estate.allProposals() == before)
        }
        #expect(try await estate.allDrawers() == drawersBefore)
        try await kit.close(handle)
    }

    @Test func proposeSystemStateStaleHandle() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "system-state-stale")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: factOffNow)
        try await kit.close(handle)

        let reader = GeniusLocusKit()
        let readerHandle = try await reader.open(storage: storage, owner: owner, now: factOffNow)
        let estate = try await reader.estate(for: readerHandle)
        let before = try await estate.allProposals()
        let drawersBefore = try await estate.allDrawers()
        let frame = SystemStateProposeFrame(
            id: "maintenance-1773500966535-0", target: "audit-break-alpha",
            kind: .disciplineViolation)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.proposeSystemState(handle, frame, now: Date(timeIntervalSince1970: 1_773_500_966))
        }
        #expect(try await estate.allProposals() == before)
        #expect(try await estate.allDrawers() == drawersBefore)
        try await reader.close(readerHandle)
    }
}
