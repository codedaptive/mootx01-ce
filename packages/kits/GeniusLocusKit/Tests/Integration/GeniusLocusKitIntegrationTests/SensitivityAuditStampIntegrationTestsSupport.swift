import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@_spi(EstateMaintenance) @testable import GeniusLocusKit

// Shared setup for the SensitivityAuditStampIntegrationTests suite: a fresh in-memory storage.

extension SensitivityAuditStampIntegrationTests {
    func storage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }
}
