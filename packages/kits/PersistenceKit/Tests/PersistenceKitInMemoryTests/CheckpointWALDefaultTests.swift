import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

struct CheckpointWALDefaultTests {
    @Test(arguments: [WalCheckpointMode.passive, .truncate])
    func testCheckpointWALDefaultAnswersNoWAL(mode: WalCheckpointMode) async throws {
        let storage: any Storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let result = try await storage.checkpointWAL(mode: mode)
        #expect(result.busy == false)
        #expect(result.log == -1)
        #expect(result.checkpointed == -1)
    }
}
