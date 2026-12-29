import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension UpgradeCommand {
    /// Records `encrypted` in `estate.json`. Call it only after the estate file has been encrypted.
    static func recordEncryptedAfterMigration(
        estate: EstateRecord, now: Date,
        write: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, Date) throws -> Void = {
            _ = try EstateManifestRefresh.refreshCurrent(
                estate: $0, encryption: $1, declaration: $2, admission: nil, now: $3)
        }
    ) throws {
        try write(estate, .encrypted, nil, now)
    }
}
