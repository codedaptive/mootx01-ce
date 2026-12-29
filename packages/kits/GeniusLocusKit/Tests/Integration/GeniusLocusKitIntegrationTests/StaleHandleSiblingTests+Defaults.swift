// Stale handles answer defaults or store nothing: the two owed reads (basisRetrainOwed and the
// unqueued-drawer count) and the dreaming HLC test seam.
import Foundation
import Testing
import GeniusLocusKitTestSupport
import SubstrateTypes
@testable import GeniusLocusKit

extension StaleHandleSiblingTests {
    @Test("the owed reads (basisRetrainOwed and the unqueued-drawer count) answer their defaults",
          .scratchDirectory, arguments: defaultReadRows)
    func staleHandleCensusDefault(_ row: DefaultReadRow) async throws {
        @Sendable func expectDefault(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
            switch row.read {
            case .basisRetrainOwed: #expect(try await kit.basisRetrainOwed(for: handle) == false)
            case .encodeUnqueuedOwed: #expect(try await kit.encodeUnqueuedOwed(handle) == 0)
            }
        }
        if row.staleness == .midClose {
            let (kit, handle) = try await openRetrainEstate(TestScratch.directory, owed: true, now: Date())
            try #require(try await kit.basisRetrainOwed(for: handle))
            try await kit.withCloseWindow(handle) {
                try #require(await kit.corpusKits[handle] != nil)
                try await expectDefault(kit, handle)
                #expect(await kit.dreamingQueues[handle] == nil)
            }
            try await kit.close(handle)
            return
        }
        let (opener, handle) = try await openBareEstate()
        let kit: GeniusLocusKit
        if row.staleness == .closed {
            try await opener.close(handle)
            kit = opener
        } else {
            kit = GeniusLocusKit()
        }
        try await expectDefault(kit, handle)
        #expect(await kit.registry[handle] == nil)
        #expect(await kit.dreamingQueues[handle] == nil)
        #expect(await kit.dreamingHLCs[handle] == nil)
        if row.staleness == .neverOpened { try await opener.close(handle) }
    }

    @Test("setting the dreaming HLC on a stale handle stores nothing", arguments: Staleness.allCases)
    func staleHandleDreamingHLCSeam(_ staleness: Staleness) async throws {
        let (opener, handle) = try await openBareEstate()
        let kit: GeniusLocusKit
        if staleness == .closed {
            try await opener.close(handle)
            kit = opener
        } else {
            kit = GeniusLocusKit()
        }
        await #expect(throws: Never.self) {
            try await kit.setDreamingHLCForTesting(HLCGenerator(nodeID: 1), for: handle)
        }
        #expect(await kit.dreamingQueues[handle] == nil)
        #expect(await kit.dreamingHLCs[handle] == nil)
        if staleness == .neverOpened { try await opener.close(handle) }
    }
}
