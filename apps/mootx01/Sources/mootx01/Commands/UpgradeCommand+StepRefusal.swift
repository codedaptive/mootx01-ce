import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension UpgradeCommand {
    enum StepRefusal: Error, Equatable {
        case daemonWouldNotStop
        case unsupportedSchema(Int)
        case notAnEstate
        case schemaVersionMismatch(expected: Int, found: Int)
        case denseProvidersStillStale([String])
        case modelPackagesUnavailable
        case childFailed(ChildExit)
        case defaultEstateMissing
        case flatLayoutConflict(flat: URL, catalog: URL, reason: FlatLayoutMigration.ReclaimRefusal?)
        case flatLayoutKeyConflict(destination: URL)
        case declarationRepairFailed(String)
        case postureRefused(EstateOpenPosture.PostureMismatch)
        case estateNeedsUpgrade(name: String, cause: String)

        var rendered: String {
            switch self {
            case .daemonWouldNotStop: return "the resident daemon could not be quiesced"
            case .unsupportedSchema(let found): return UpgradeCommand.unsupportedSchemaRefusal(found: found)
            case .notAnEstate:
                return "refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed"
            case let .schemaVersionMismatch(expected, found):
                return "expected LocusKit schema \(expected) after the hop, found \(found)"
            case .denseProvidersStillStale(let names):
                return "provider bases still at an earlier format: \(names.joined(separator: ", "))"
            case .modelPackagesUnavailable: return "model package installation reported failure"
            case .childFailed(let exit): return exit.description
            case .declarationRepairFailed(let reason): return reason
            case .postureRefused(let mismatch): return mismatch.description
            case let .estateNeedsUpgrade(name, cause):
                return "estate \(name) needs upgrade: \(cause); run mootx01 upgrade"
            case .flatLayoutKeyConflict(let destination):
                return "the key held for \(destination.path) cannot be shown to be this estate's; the flat estate was not moved"
            case .defaultEstateMissing: return "the catalog names no default estate; nothing was changed"
            case let .flatLayoutConflict(flat, catalog, reason):
                return """
                    two default estates found and nothing was changed.
                        flat:    \(flat.path)
                        catalog: \(catalog.path)
                        \(reason.map { "\($0)." } ?? "")
                        Move or remove one of them, then run the command again
                    """
            }
        }
    }
}
