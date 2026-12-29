import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    static func retireLegacyEncryptionOptOut(
        estate: EstateRecord, admission: SchemaUpgradeAdmission, now: Date,
        refresh: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, SchemaUpgradeAdmission?, Date)
            throws -> GeniusLocusKitSchemaMigrations.ManifestRefreshOutcome = EstateManifestRefresh.refreshCurrent
    ) throws {
        let marker = estate.legacyEncryptionOptOutURL
        guard FileManager.default.fileExists(atPath: marker.path) else { return }
        do {
            let declared = try EstateManifestRefresh.declaredEncryption(estate)
            if declared == .off {
                try FileManager.default.removeItem(at: marker)
                print("  ✓ removed the legacy no-encrypt marker; \(EstateCatalogNames.manifest) records off")
                return
            }
            // The ciphertext classification covers encrypted, unreadable and too-short files.
            // Never request plaintext here; only an encrypted declaration proves the opt-out is obsolete.
            if estate.backend == .sqlite, EstateOpenPosture.fileState(at: estate.databaseURL) == .ciphertext {
                guard declared == .encrypted else {
                    print("  · legacy no-encrypt marker left in place: the estate file is not a readable plaintext database, so no plaintext choice is recorded")
                    return
                }
                try FileManager.default.removeItem(at: marker)
                print("  ✓ removed the legacy no-encrypt marker; the estate is encrypted, so \(EstateCatalogNames.manifest) keeps its declaration")
                return
            }
            switch try refresh(estate, .plaintext, declared, admission, now) {
            case .written, .alreadyMatched:
                try FileManager.default.removeItem(at: marker)
                print("  ✓ recorded the --no-encrypt choice in \(EstateCatalogNames.manifest) and removed the legacy marker")
            case .pending:
                print("  · legacy no-encrypt marker left in place: a key is held for this estate, so its encryption is pending and \(EstateCatalogNames.manifest) records nothing")
            }
        } catch {
            if let mismatch = error as? EstateOpenPosture.PostureMismatch {
                throw Self.refusePosture(mismatch)
            }
            print("  ✗ legacy no-encrypt marker left in place: \(error)")
            throw error
        }
    }
}
