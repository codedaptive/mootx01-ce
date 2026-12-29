import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension DerivationSyncStorageForwardingTests {
    @Test(arguments: [false, true])
    func databaseHasUserTablesReachesBase(hasTables: Bool) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        if hasTables { try await base.open(schema: schema) }
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        #expect(try await wrapper.databaseHasUserTables() == hasTables)
        #expect(base.calls == ["databaseHasUserTables"])
    }

    @Test func openExistingForUpgradeReachesBase() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        try await wrapper.openExistingForUpgrade(schema: schema)
        #expect(base.calls == ["openExistingForUpgrade derivation-sync-storage-forwarding"])
    }
}
