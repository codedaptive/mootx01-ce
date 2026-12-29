import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension UpgradeCommand {
    static func encryptionOfferApplies(
        to estate: EstateRecord, fileState: EstateOpenPosture.FileState
    ) -> Bool {
        guard fileState == .plaintext else { return false }
        do {
            return try EstateManifestRefresh.declaredEncryption(estate) != .off
        } catch {
            return false
        }
    }
}
