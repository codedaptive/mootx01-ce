// UpgradeCommand+vaultClassBackfill.swift
//
// The vault-class backfill estate step and the backfill it runs.

import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import VaultKit

extension UpgradeCommand {
    /// Mark the drawers vault import captured before it marked them: the
    /// vault-class bit (LocusKit operational bit 30) that keeps their text away
    /// from the cloud Jev judge, through VaultKit's
    /// `VaultClassMarker.backfill`, which writes bit 30 and no other bit (bit
    /// 18, the reserved locked zone, is untouched by every upgrade step). The
    /// drawers it marks are those LocusKit's vault-import rule matches. One
    /// transaction; a second run changes nothing. Opened inside the resident
    /// server's pause with the estate's own key custody, as the other estate
    /// steps open it. SQLite only: a PostgreSQL estate has no database file here,
    /// so the step returns at its file check.
    ///
    /// Succeeds on completion or when there is no estate yet.
    func runVaultClassBackfill(estate: EstateRecord, home: URL) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ vault-class backfill failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "vault-class backfill",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            try await Self.vaultClassBackfill(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5.0), encryptionConfig: encryption))
        }
        #else
        return
        #endif
    }

    /// The vault-class backfill over the estate `configuration` opens, with
    /// the step's transcript lines. Separated from the quiesce for the tests,
    /// which run it on fixture estates only.
    static func vaultClassBackfill(configuration: EstateConfiguration) async throws {
        do {
            let storage = try SQLiteStorage(configuration: configuration)
            let marked: Int
            do {
                marked = try await VaultClassMarker.backfill(storage: storage)
            } catch {
                await storage.close()
                throw error
            }
            await storage.close()
            print(marked == 0
                  ? "  ✓ vault-class marks: nothing to backfill"
                  : "  ✓ vault-class backfill: \(marked) vault-imported drawer(s) marked")
        } catch {
            print("  ✗ vault-class backfill failed: \(error)\n    Run `mootx01 upgrade` to retry.")
            throw error
        }
    }
}
