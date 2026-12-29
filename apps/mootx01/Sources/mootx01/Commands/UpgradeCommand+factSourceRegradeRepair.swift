import Foundation
import GeniusLocusKit
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    func runFactSourceRegradeRepair(estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ fact source re-grade repair failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "fact source re-grade repair",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            try await Self.factSourceRegradeRepair(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5.0), encryptionConfig: encryption),
                admission: admission, now: now)
        }
        #else
        return
        #endif
    }

    static func accessFieldRepairLines(_ repaired: AccessFieldRepair.Counts) -> [String] {
        var lines = [repaired.total == 0
            ? "  ✓ access fields: every sensitivity and trust value is declared, none secret and public"
            : "  ✓ access-field repair: \(repaired.drawers) drawer(s), \(repaired.kgFacts) fact(s) and \(repaired.tunnels) tunnel(s) written to the next stricter declared, fileable access"]
        if repaired.forbiddenCombinations > 0 {
            lines.append("  · forbidden combinations: \(repaired.forbiddenCombinations) repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves")
        }
        return lines
    }

    static func fingerprintRefreshLine(_ rewritten: Int) -> String {
        rewritten == 0
            ? "  ✓ drawer fingerprints: every stored fingerprint is the one its row hashes to"
            : "  ✓ drawer fingerprints: \(rewritten) rewritten to the one the row hashes to"
    }

    static func factSourceRegradeRepair(
        configuration: EstateConfiguration, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        do {
            let storage = try SQLiteStorage(configuration: configuration)
            let repaired: AccessFieldRepair.Counts
            let refreshed: Int
            let demoted: Int
            let regraded: LaxFactRegrade.Counts
            do {
                repaired = try await repairLocusKitAccessFields(storage: storage, admission: admission, now: now)
                refreshed = try await DrawerFingerprintRefresh.backfill(storage: storage)
                demoted = try await AcceptedFactRegrade.backfill(storage: storage, now: now)
                regraded = try await LaxFactRegrade.backfill(storage: storage, now: now)
            } catch {
                await storage.close()
                throw error
            }
            await storage.close()
            accessFieldRepairLines(repaired).forEach { print($0) }
            print(fingerprintRefreshLine(refreshed))
            print(demoted == 0
                  ? "  ✓ accepted facts: none laxer than their source"
                  : "  ✓ accepted-fact re-grade: \(demoted) accepted fact(s) contested, each under the stricter of its own access and its source's")
            print(regraded.regraded == 0
                  ? "  ✓ active, pending and contested facts: none laxer than their source, no floor to record"
                  : "  ✓ active-fact re-grade: \(regraded.regraded) fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked")
            if regraded.fellBack > 0 {
                print("  ✓ filed-access floors: \(regraded.fellBack) fact(s) read against their source's access today: its audit trail does not give its access at the fact's filing")
            }
            if regraded.trailCleared > 0 {
                print("  ✓ trail-cleared floors: \(regraded.trailClearedFields) field(s) on \(regraded.trailCleared) fact(s) cleared by their source's audit trail at the fact's filing: each event reason names them")
            }
        } catch {
            print("  ✗ fact source re-grade repair failed: \(error)\n    Run `mootx01 upgrade` to retry.")
            throw error
        }
    }
}
