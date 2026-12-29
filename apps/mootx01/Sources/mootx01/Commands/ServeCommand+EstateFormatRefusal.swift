#if os(macOS)
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension ServeCommand {
    struct EstateFormatRefusal: Error, Sendable, Equatable, CustomStringConvertible {
        let databasePath: String
        let chain: String

        init(databasePath: String, error: EstateFormatError) {
            self.databasePath = databasePath
            switch error {
            case let .migrationRequired(_, .formatStamp(stored, _)):
                chain = Self.stampAdmissionText(stored)
            case let .migrationRequired(_, cause):
                chain = GLKMigrationCatalogError.migrationRequired(cause: cause).description
            case let .unsupported(found, _):
                chain = Self.stampAdmissionText(found)
            case let .belowCompiledFloor(found, floor):
                chain = GLKMigrationCatalogError.belowCompiledFloor(found: found, floor: floor).description
            case .storage:
                chain = "estate-format store: \(error.description)"
            }
        }

        private static func stampAdmissionText(_ found: EstateFormatVersion) -> String {
            do {
                _ = try GLKMigrationCatalog.admitStamp(
                    found, floor: GLKMigrationCatalog.compiledFloor,
                    offlineUpgrade: false, chainReachesCurrent: false
                )
                return GLKMigrationCatalogError.migrationRequired(
                    cause: .formatStamp(stored: found, required: .current)
                ).description
            } catch {
                return error.description
            }
        }

        var description: String {
            "cannot open SQLite estate at \(databasePath.debugDescription): \(chain)"
        }
    }
}

#endif
