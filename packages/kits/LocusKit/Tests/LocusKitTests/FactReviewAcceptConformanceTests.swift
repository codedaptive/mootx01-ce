import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite("Fact review accept shared vectors")
struct FactReviewAcceptConformanceTests {
    private struct Vector: Decodable {
        struct Case: Decodable {
            let before: Int64
            let after: Int64
        }
        let format: String
        let accept: [Case]
    }

    /// Every shared accept case clears bit 15 while preserving all other bits, including bit 14.
    @Test
    func acceptClearsBitFifteenAndNothingElse() async throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/fact_review_accept_v1.json")
        let vector = try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
        #expect(vector.format == "fact-review-accept-v1")
        #expect(vector.accept.count == 4)
        let store = try await DrawerStore(storage: InMemoryStorage(configuration:
            EstateConfiguration(estateID: UUID(), backend: .inMemory)), now: TestInstant.now)
        for (index, item) in vector.accept.enumerated() {
            let id = "review-\(index)"
            try await store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: "o",
                sourceDrawerID: "", operationalBitmap: item.before, filedAt: Date(timeIntervalSince1970: 0)))
            if item.before & KGFact.factVectorsIndexedFlag != 0 {
                _ = try await store.setFactVectorsIndexed(factID: id, indexed: true)
            }
            try await store.acceptKGFact(id: id, changedBy: "reviewer", now: Date(timeIntervalSince1970: 1))
            #expect(try await store.getKGFact(id: id)?.operationalBitmap == item.after,
                    "case \(index), before \(item.before), after \(item.after)")
        }
    }
}
