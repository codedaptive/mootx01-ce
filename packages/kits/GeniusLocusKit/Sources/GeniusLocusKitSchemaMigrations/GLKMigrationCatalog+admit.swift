import GeniusLocusKit
import PersistenceKit

extension GLKMigrationCatalog {
    /// Admit the estate on `storage` by its format stamp. Reads the stamp with no DDL and no write.
    ///
    /// - Parameter offlineUpgrade: false for a runtime open or an install, which passes only a
    ///   current stamp at the current storage layout; true for `mootx01 upgrade`, which also passes
    ///   a historical stamp the compiled chain carries to the current format.
    /// - Returns: the admitted stamp; never `.historical` when `offlineUpgrade` is false.
    /// - Throws: `GLKMigrationCatalogError` for a refusal, an older storage layout included;
    ///   `EstateFormatError.storage` when the stamp cannot be read.
    public static func admit(storage: any Storage, offlineUpgrade: Bool) async throws -> StampAdmission {
        let stamp: EstateFormatVersion?
        do {
            stamp = try await EstateFormatStore(storage: storage).readIfPresent()
        } catch let EstateFormatError.migrationRequired(_, cause) {
            throw GLKMigrationCatalogError.migrationRequired(cause: cause)
        }
        return try admitStamp(
            stamp, floor: compiledFloor, offlineUpgrade: offlineUpgrade,
            chainReachesCurrent: chainReachesCurrent(floor: compiledFloor, compiledHops: compiledHops))
    }
}
