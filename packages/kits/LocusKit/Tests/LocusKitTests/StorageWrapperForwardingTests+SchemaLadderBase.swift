import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

extension StorageWrapperForwardingTests {
    @Test("each wrapper answers with its base's ladder base: present over a backend, absent over a base without one",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"], [true, false])
    func schemaLadderBaseIsTheBasesAnswer(wrapperName: String, baseHasLadderBase: Bool) {
        let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let base: any Storage = baseHasLadderBase ? memory : RecordingStorage(base: memory)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        #expect((wrapper.schemaLadderBase() != nil) == baseHasLadderBase)
    }
}
