#if os(macOS)
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension DrainCommand {
    static func refreshManifest(
        estate: EstateRecord, encryption: EstateManifest.Encryption,
        declaration: EstateManifest.Encryption?, now: Date
    ) throws -> Bool {
        try EstateManifestRefresh.refreshCurrent(
            estate: estate, encryption: encryption, declaration: declaration, admission: nil, now: now) == .written
    }
}
#endif
