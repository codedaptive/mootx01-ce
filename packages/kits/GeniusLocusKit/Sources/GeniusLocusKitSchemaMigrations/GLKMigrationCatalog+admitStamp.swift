import GeniusLocusKit

extension GLKMigrationCatalog {
    public static func admitStamp(
        _ stamp: EstateFormatVersion?,
        floor: EstateFormatVersion?,
        offlineUpgrade: Bool,
        chainReachesCurrent: Bool
    ) throws(GLKMigrationCatalogError) -> StampAdmission {
        guard let stamp else { throw .migrationRequired(cause: .unstamped) }
        if stamp == .current { return .current }
        if stamp > .current { throw .unsupportedFuture(found: stamp, current: .current) }
        if let floor, stamp < floor { throw .belowCompiledFloor(found: stamp, floor: floor) }
        guard offlineUpgrade else {
            throw .migrationRequired(cause: .formatStamp(stored: stamp, required: .current))
        }
        guard chainReachesCurrent else { throw .noHistoricalMigrationsCompiled(current: .current) }
        return .historical(found: stamp)
    }
}
