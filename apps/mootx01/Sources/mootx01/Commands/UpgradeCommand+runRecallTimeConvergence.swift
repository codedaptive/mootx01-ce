import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    func runRecallTimeConvergence(estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ recall time convergence failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "recall time convergence",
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
                try await kit.close(handle)
                await storage.close()
                let raw = try SQLiteStorage(configuration: configuration)
                let report = try await RecallTimeConvergence.run(storage: raw, admission: admission)
                await raw.close()
                print("  ✓ recall times: \(report.rewritten) rewritten to milliseconds, "
                    + "\(report.unreadable) unreadable left unchanged (of \(report.examined) recall traces)")
                return
            } catch {
                print("""
                      ✗ recall time convergence failed: \(error)
                        Rows already rewritten keep the millisecond form. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }
}
