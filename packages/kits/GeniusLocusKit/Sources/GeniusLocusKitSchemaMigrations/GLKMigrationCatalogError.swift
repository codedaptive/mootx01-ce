import GeniusLocusKit
import Foundation

public enum GLKMigrationCatalogError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    case noHistoricalMigrationsCompiled(current: EstateFormatVersion)
    case belowCompiledFloor(found: EstateFormatVersion, floor: EstateFormatVersion)
    case unsupportedFuture(found: EstateFormatVersion, current: EstateFormatVersion)
    case migrationRequired(cause: MigrationRequiredCause)
    case notNewDatabase(found: EstateFormatVersion)
    case tokenForAnotherDatabase

    public var description: String {
        switch self {
        case let .migrationRequired(cause):
            return cause.description
        case let .notNewDatabase(found):
            return "estate format \(found) is already stamped; only a new database takes the current layout"
        case .tokenForAnotherDatabase:
            return "the new-database token was minted for another database"
        case let .noHistoricalMigrationsCompiled(current):
            return "this GLK \(current) build contains no historical migration capsules"
        case let .belowCompiledFloor(found, floor):
            return EstateFormatError.belowCompiledFloor(found: found, floor: floor).description
        case let .unsupportedFuture(found, current):
            return "estate format \(found) is newer than this GLK \(current) runtime"
        }
    }
}
