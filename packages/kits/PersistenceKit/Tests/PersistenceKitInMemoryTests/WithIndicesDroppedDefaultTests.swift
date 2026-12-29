import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

struct WithIndicesDroppedDefaultTests {
    @Test func defaultRunsTheBodyUnchanged() async throws {
        let storage: any Storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let result = try await storage.withIndicesDropped(["undeclared", "another"]) { 42 }
        #expect(result == 42)
    }
}
