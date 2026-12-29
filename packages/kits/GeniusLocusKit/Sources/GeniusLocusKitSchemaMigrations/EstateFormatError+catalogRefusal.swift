import GeniusLocusKit

extension EstateFormatError {
    /// Maps a catalog refusal to its format error, or nil for non-format refusals.
    public init?(catalogRefusal: GLKMigrationCatalogError) {
        switch catalogRefusal {
        case let .belowCompiledFloor(found, floor):
            self = .belowCompiledFloor(found: found, floor: floor)
        case let .unsupportedFuture(found, current):
            self = .unsupported(found: found, current: current)
        case let .migrationRequired(cause):
            self = .migrationRequired(current: .current, cause: cause)
        case .noHistoricalMigrationsCompiled, .notNewDatabase, .tokenForAnotherDatabase:
            return nil
        }
    }
}
