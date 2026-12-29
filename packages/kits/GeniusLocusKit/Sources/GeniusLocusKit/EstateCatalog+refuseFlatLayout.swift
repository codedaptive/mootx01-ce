import Foundation

extension EstateCatalog {
    static func refuseFlatLayout() throws {
        let flat = configurationDirectory.appendingPathComponent(EstateCatalogNames.database, isDirectory: false)
        if FileManager.default.fileExists(atPath: flat.path) {
            throw EstateCatalogError.migrationRequired(flat: flat)
        }
    }
}
