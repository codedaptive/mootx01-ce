import Foundation
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import PersistenceKit

extension AriaMCPMain {
    static func wireSemanticRecall(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        storage: any Storage,
        formatStep: FormatStep,
        newEstateEncryption: (encryption: EstateManifest.Encryption, declaration: EstateManifest.Encryption?)?,
        estate: EstateRecord,
        frozen: Bool,
        redactedSecret: String?,
        now: Date
    ) async {
        do {
            switch formatStep {
            case .create(let token):
                let preparation = try await GLKMigrationCatalog.createCurrentLayout(
                    kit: kit, handle: handle, newDatabase: token, now: now)
                if let newEstateEncryption, case .written = try EstateManifestRefresh.refreshCurrent(
                    estate: estate, encryption: newEstateEncryption.encryption,
                    declaration: newEstateEncryption.declaration, admission: nil, now: now) {
                    Logging.stderr.log("ARIA_MCP: estate manifest refreshed (format \(preparation.format), schema \(GeniusLocusKitSchema.version))")
                }
            case .prepare:
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
            case .none:
                break
            }
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, frozen: frozen, now: now)
            Logging.stderr.log("ARIA_MCP recall lit: LocusKit semantic recall (structural/BM25) + CorpusKit/SynapseKit vector recall.")
        } catch {
            fputs("ARIA_MCP fatal: cannot wire semantic recall: \(redactPostgresSecrets("\(error)", connectionString: redactedSecret))\n", stderr)
            exit(1)
        }
    }
}
