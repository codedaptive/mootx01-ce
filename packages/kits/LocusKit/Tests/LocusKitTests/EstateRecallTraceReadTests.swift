// codechi:test zut
import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

@Suite struct EstateRecallTraceReadTests {

    @Test(arguments: [
        (id: "t-known", target: "drawer-A"),
        (id: "t-missing", target: nil),
        (id: "", target: nil),
    ] as [(id: String, target: String?)])
    func getRecallTrace(id: String, target: String?) async throws {
        let recalledAt = Date(timeIntervalSince1970: 1_791_220_920)
        let estate = try await Estate.create(
            storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            owner: OwnerCredentials(ownerIdentifier: "trace-owner"),
            now: recalledAt)
        try await estate.insertRecallTraces([
            RecallTraceItem(id: "t-other", target: "drawer-B", recalledAt: recalledAt.addingTimeInterval(60)),
            RecallTraceItem(id: "t-known", target: "drawer-A", recalledAt: recalledAt),
        ], now: recalledAt)

        let row = try await estate.getRecallTrace(id: id)

        #expect(row?.target == target)
        #expect(row?.id == (target == nil ? nil : id))
        #expect(row?.recalledAt == (target == nil ? nil : recalledAt))
    }
}
