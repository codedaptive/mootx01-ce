import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite struct SensitivityFilteredStorageSeamTests {
    @Test(arguments: [Optional<AdjectiveSensitivity>.none, .restricted])
    func overKeepsHandedSeamAndCeiling(ceiling: AdjectiveSensitivity?) {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let counter = ProviderCounter()
        let inbound = InboundSyncStorage(wrapping: base, now: { counter.now() })
        let wrapper = ceiling.map { SensitivityFilteredStorage(over: inbound, ceiling: $0) }
            ?? SensitivityFilteredStorage(over: inbound)

        #expect(counter.count == 0)
        #expect(wrapper.base === inbound)
        #expect(wrapper.syncCeiling == (ceiling ?? .elevated))
    }

    @Test func wrappingBuildsFreshSeamWithItsOwnClock() {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let inbound = InboundSyncStorage(wrapping: base, now: { Date(timeIntervalSince1970: 100) })
        let wrapper = SensitivityFilteredStorage(wrapping: inbound, now: { Date(timeIntervalSince1970: 200) })

        #expect(wrapper.base !== inbound)
        #expect((wrapper.base.base as? InboundSyncStorage) === inbound)
        #expect(wrapper.base.now() == Date(timeIntervalSince1970: 200))
    }
}
