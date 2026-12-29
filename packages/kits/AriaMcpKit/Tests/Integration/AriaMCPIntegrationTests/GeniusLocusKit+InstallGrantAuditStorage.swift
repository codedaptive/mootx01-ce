// GeniusLocusKit+InstallGrantAuditStorage.swift: swaps an open estate's storage for the audit decorator
// ReadUnderGrantFixture.grant installs.

@testable import GeniusLocusKit
import PersistenceKit

extension GeniusLocusKit {
    func installGrantAuditStorage(_ handle: EstateHandle, storage: any Storage) {
        storages[handle] = storage
    }
}
