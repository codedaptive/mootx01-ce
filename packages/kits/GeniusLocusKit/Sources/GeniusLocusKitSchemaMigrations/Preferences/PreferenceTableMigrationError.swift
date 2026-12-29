import GeniusLocusKit
import FactExtractionKit
import Foundation
import MootProductIdentity

public enum PreferenceTableMigrationError: Error, Equatable, Sendable, CustomStringConvertible {
    case migrationRequired(cause: MigrationRequiredCause)
    case unsupportedFuture(found: EstateFormatVersion, current: EstateFormatVersion)
    case unreadable
    case notAnObject
    case repeatsAKey
    case sectionNotAnObject(String)
    case notAString(String)
    case unwritten(String)

    public var description: String {
        switch self {
        case .migrationRequired(let cause): return cause.description
        case let .unsupportedFuture(found, current):
            return GLKMigrationCatalogError.unsupportedFuture(found: found, current: current).description
        case .unreadable: return "config.json is unreadable"
        case .notAnObject: return "config.json is not a well formed JSON object"
        case .repeatsAKey: return "config.json repeats a key"
        case .sectionNotAnObject(let section): return "config.json \(section) is not a JSON object"
        case .notAString(let key): return "config.json \(key) is not a string"
        case .unwritten(let reason): return reason
        }
    }
}
