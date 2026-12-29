import ArgumentParser
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations

extension InstallCommand {
    static func recordNoEncryptChoice(
        estate: EstateRecord, now: Date,
        refresh: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, SchemaUpgradeAdmission?, Date)
            throws -> GeniusLocusKitSchemaMigrations.ManifestRefreshOutcome = EstateManifestRefresh.refreshCurrent
    ) throws -> [String] {
        try EstateCatalog.refuseInsideInstallTree(estate.directory)
        let declared = try EstateManifestRefresh.declaredEncryption(estate)
        if declared == .off {
            return [Self.offDeclarationLine]
        }
        do {
            if try refresh(estate, .plaintext, declared, nil, now) == .pending {
                return [
                    "Estate encryption: the --no-encrypt choice was not recorded: a key is held for this estate, so its encryption is pending.",
                    "  Run `mootx01 upgrade` to encrypt it.",
                ]
            }
        } catch {
            throw ValidationError(
                "could not record the --no-encrypt choice in the estate manifest: \(error)")
        }
        return [
            "Estate encryption: DISABLED (--no-encrypt). The estate will be stored unencrypted.",
            "  Run `mootx01 upgrade` at any time to encrypt it.",
        ]
    }
}
