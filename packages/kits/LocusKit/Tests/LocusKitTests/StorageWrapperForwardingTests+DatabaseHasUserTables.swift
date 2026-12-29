import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

extension StorageWrapperForwardingTests {
    @Test("each wrapper forwards the database user-tables fact or error",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"],
          [Result<Bool, StorageError>.success(true), .success(false),
           .failure(.backendError(underlying: "database_has_user_tables: refused"))])
    func databaseHasUserTablesIsTheBasesAnswer(
        wrapperName: String, outcome: Result<Bool, StorageError>
    ) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            databaseHasUserTablesOutcome: outcome)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let answer: Result<Bool, StorageError>
        do {
            answer = .success(try await wrapper.databaseHasUserTables())
        } catch let error as StorageError {
            answer = .failure(error)
        }
        #expect(answer == outcome)
        #expect(base.calls == ["databaseHasUserTables"])
    }
}
