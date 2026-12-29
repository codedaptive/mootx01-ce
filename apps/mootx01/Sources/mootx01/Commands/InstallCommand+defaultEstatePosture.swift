import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

extension InstallCommand {
    static func defaultEstatePosture(
        estate: EstateRecord, now: Date,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?
    ) throws -> String? {
        let state = EstateOpenPosture.fileState(at: estate.databaseURL)
        guard state == .absent || state == .empty else { return nil }
        switch try EstateManifestRefresh.declaredEncryption(estate) {
        case .plaintext:
            try clearStalePlaintextDeclaration(estate: estate, now: now, provideKey: provideKey)
            return "Estate encryption: a stale --no-encrypt choice was cleared; the new estate will be created ENCRYPTED (the default)."
        case .off:
            return offDeclarationLine
        case .encrypted, nil:
            return nil
        }
    }
}
