import Foundation
import GeniusLocusKit

extension EstateManifestRefresh {
    static func refreshPosture(estate: EstateRecord, format: EstateFormatVersion,
                               encryption: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
                               now: Date, custody: (any GLKEstateKeyCustody)? = nil) throws -> ManifestRefreshOutcome {
        func resolvedEncryption() throws -> EstateManifest.Encryption? {
            #if canImport(Security) && canImport(PersistenceKitSQLite)
            if let custody {
                return try EstateOpenPosture.refreshEncryption(encryption, declaration: declaration,
                                                               for: estate, custody: custody)
            }
            #endif
            return try EstateOpenPosture.refreshEncryption(encryption, declaration: declaration, for: estate)
        }
        guard let word = try resolvedEncryption() else { return .pending }
        return try refresh(estate: estate, format: format, encryption: word, now: now) ? .written : .alreadyMatched
    }
}
