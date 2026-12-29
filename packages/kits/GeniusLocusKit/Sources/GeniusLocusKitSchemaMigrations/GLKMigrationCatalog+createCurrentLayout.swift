import GeniusLocusKit
import Foundation

extension GLKMigrationCatalog {
    /// Give a NEW database the current layout and stamp it current (S-195's
    /// creation stamp), before the caller invokes `wireGLKSubstores`.
    /// `newDatabase` is the classifier's proof, taken before the store opened
    /// (`EstateDatabaseClassifier.classify(storage:)` on a PostgreSQL or InMemory
    /// storage, `sqliteFile(at:)` on a SQLite path).
    ///
    /// The stamp is read again first: a stamped database is refused
    /// (`notNewDatabase`) with nothing written, so a token cannot be spent on
    /// a stamped estate. Then the token's database identity is compared with
    /// the estate storage's (`kit.migrationStorage(for:)`): a token minted for
    /// another database is refused (`tokenForAnotherDatabase`) with nothing
    /// written, and a storage identity that cannot be computed throws
    /// `EstateFormatError.storage`. Otherwise each component's schema, then
    /// the tableless composite, is opened and the stamp is written last. No capsule runs and no migration
    /// completion is recorded. No geometry normalization runs either: a
    /// database this build creates has zero reserved bytes per page
    /// (`GeometryNormalizationTests.newEstateNeedsNoGeometryNormalization`
    /// pins it), so there is nothing to repair.
    public static func createCurrentLayout(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        newDatabase: NewEstateDatabase,
        now: Date
    ) async throws -> GLKMigrationPreparation {
        let storage = try await kit.migrationStorage(for: handle)
        let formatStore = EstateFormatStore(storage: storage)
        if let found = try await formatStore.readIfPresent() {
            throw GLKMigrationCatalogError.notNewDatabase(found: found)
        }
        guard try newDatabase.isFor(storage) else {
            throw GLKMigrationCatalogError.tokenForAnotherDatabase
        }
        try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        try await formatStore.stamp(.current, now: now)
        return GLKMigrationPreparation(format: .current, migrated: false, migrationState: nil)
    }
}
