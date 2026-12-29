import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension AriaMCPMain {
    static func admitEstateStamp(_ found: EstateFormatVersion) throws {
        do throws(GLKMigrationCatalogError) {
            _ = try GLKMigrationCatalog.admitStamp(
                found, floor: GLKMigrationCatalog.compiledFloor,
                offlineUpgrade: false, chainReachesCurrent: false)
        } catch .migrationRequired(let cause) {
            throw EstateFormatError.migrationRequired(current: .current, cause: cause)
        } catch {
            if let refusal = EstateFormatError(catalogRefusal: error) { throw refusal }
            throw error
        }
    }
}
