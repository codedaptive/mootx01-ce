import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootFactExtractorActivation
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    func runTemplateFactReprojection(estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let settingsDirectory = estate.kind == .registered ? EstateCatalog.configurationDirectory : estate.directory
        let library: FactTemplateLibrary
        do {
            guard let installed = try InstalledTemplateLibrary.load(settingsDirectory: settingsDirectory) else {
                print("  ✓ template facts: no selector package configured; stored facts unchanged")
                return
            }
            library = installed
        } catch {
            print("  ✗ template fact re-projection failed — the selector package's template library is refused: \(error)")
            throw error
        }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ template fact re-projection failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "template fact re-projection",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                let report = try await GLKMigrationCatalog.reprojectTemplateFacts(
                    kit: kit, handle: handle, admission: admission, library: library)
                try await kit.close(handle)
                await storage.close()
                print("  ✓ template facts: \(report.rewritten) re-projected (\(report.converted) converted from v3 fields), "
                    + "\(report.unchanged) already current, "
                    + "\(report.missingTemplate) with a template the library lacks, \(report.unprojectable) unprojectable, "
                    + "\(report.missingFact) without a fact row, \(report.awaitingAcceptance) awaiting acceptance "
                    + "(of \(report.examined))")
                return
            } catch {
                print("""
                      ✗ template fact re-projection failed: \(error)
                        Facts already re-projected keep their new triple. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }
}
