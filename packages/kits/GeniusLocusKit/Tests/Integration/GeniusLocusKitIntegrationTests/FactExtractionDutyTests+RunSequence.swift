import Foundation
import PersistenceKit
import QueueKit
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    @Test("fact extraction stamps caller time and source sequence")
    func factExtractionRunStampsCallerNowOrderedBySequence() async throws {
        let (kit, handle) = try await openEstate(owner: "run-sequence")
        let first = try await capture(kit, handle, content: "First source.")
        let second = try await capture(kit, handle, content: "Second source.")
        let third = try await capture(kit, handle, content: "Third source.")
        _ = try await activateTwoWindowExtractor(kit, handle, recipe: "run-sequence")
        let orderedIDs = [first.id, second.id, third.id].sorted()

        let result = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(result.scannedSources == 3)
        let queue = try #require(await kit.dreamingQueues[handle])
        let backend = try #require(queue.backend as? PersistenceKitBackend)
        let rows = try await backend.storage.rowStore.query(table: queueKitTableName,
            where: .and([
                .eq(Column(table: queueKitTableName, name: "stream_id"), .text(GeniusLocusKit.factWorkStream.rawValue)),
                .eq(Column(table: queueKitTableName, name: "status"), .text("checkpoint")),
            ]), orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 3)
        for (id, logicalCount) in zip(orderedIDs, [Int64(0), 1, 2]) {
            let row = try #require(rows.first { row in
                guard case let .blob(payload)? = row["payload"],
                      let state = try? JSONDecoder().decode(FactExtractionProgress.self, from: payload) else { return false }
                return state.sourceID == id
            })
            #expect(row["physical_time"] == .int(1_700_000_000_000))
            #expect(row["logical_count"] == .int(logicalCount))
        }
    }
}
