// UpgradeCommand+runSearchProjectionBackfill.swift
//
// The kg_facts search projection backfill estate step.

import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite

extension UpgradeCommand {
    /// Populate `kg_facts.searchProjection` and
    /// `kg_facts.searchProjectionVersion` for rows that the v19 → v20
    /// migration added those columns to. A fact with an empty
    /// `searchProjection` is invisible to any consumer that filters on the
    /// projection (the contract: a row must carry a non-empty, current-version
    /// projection to participate in fact-search results). `mootx01 upgrade`
    /// is the ONLY migration vehicle — no detection or
    /// prompting lives anywhere else.
    ///
    /// Idempotent: rows whose searchProjectionVersion already matches are
    /// skipped. A second run over a fully-projected estate reports scanned: 0
    /// and changes nothing.
    /// The backfill's store open runs at the executing command's `now`.
    /// Succeeds on completion or when there is nothing to backfill. Throws on failure.
    func runSearchProjectionBackfill(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        // Absent estate means first run — serve creates new estates post-v20;
        // there is nothing to backfill.
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }

        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ kg_facts search-projection backfill failed — estate key unavailable: \(error)")
            throw error
        }

        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "kg_facts search-projection backfill",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let report = try await KGFactSearchProjectionBackfillGateway.run(storage: storage, now: now)
                await storage.close()
                if report.scanned == 0 {
                    print("  ✓ kg_facts search-projection: nothing to backfill")
                } else {
                    print("  ✓ kg_facts search-projection backfill: \(report.scanned) scanned")
                }
                return
            } catch {
                print("""
                      ✗ kg_facts search-projection backfill failed: \(error)
                        Every row remains findable in its current shape. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }
}
