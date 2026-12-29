import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    /// Open an estate through a caller-supplied configuration and count its
    /// drawers.
    ///
    /// Exists so consumers can prove a posture decision actually OPENS the file
    /// rather than merely describing it: a wrong SQLCipher key surfaces here as a
    /// thrown error instead of a count. Takes a full `EstateConfiguration` so the
    /// caller supplies its own encryption config, which is the part under test.
    ///
    /// - Parameter now: the instant the store's open runs at (stamps a fresh
    ///   estate's manifest `created_at` / `last_modified`). The caller
    ///   supplies it.
    public static func drawerCount(
        of configuration: EstateConfiguration, now: Date
    ) async throws -> Int {
        let storage = try SQLiteStorage(configuration: configuration)
        let store = try await DrawerStore(storage: storage, now: now)
        return try await store.allDrawers().count
    }
}
