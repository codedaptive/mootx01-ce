import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

extension StorageWrapperForwardingTests {
    @Test("each wrapper forwards the upgrade schema once and returns the base's outcome",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"],
          [Result<Void, StorageError>.success(()),
           .failure(.backendError(underlying: "open_existing_for_upgrade: refused"))])
    func openExistingForUpgradeReachesTheBaseAndReturnsItsAnswer(
        wrapperName: String, outcome: Result<Void, StorageError>
    ) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            openExistingForUpgradeOutcome: outcome)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let answer: Result<Bool, StorageError>
        do {
            try await wrapper.openExistingForUpgrade(schema: SchemaDeclaration(
                kitID: "wrapper-upgrade-probe", version: 1, tables: []))
            answer = .success(true)
        } catch let error as StorageError {
            answer = .failure(error)
        }
        #expect(answer == outcome.map { true })
        #expect(base.calls == ["openExistingForUpgrade wrapper-upgrade-probe"])
    }
}
