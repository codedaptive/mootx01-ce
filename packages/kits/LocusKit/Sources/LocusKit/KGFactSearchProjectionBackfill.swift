// KGFactSearchProjectionBackfill.swift
//
// One-shot, re-runnable backfill that populates `kg_facts.searchProjection`
// and `kg_facts.searchProjectionVersion` for rows the v19 → v20 migration
// added those columns to. A fact with an empty `searchProjection` is
// invisible to any consumer that filters on the projection (the contract:
// a row must carry a non-empty, current-version projection to participate
// in fact-search results).
//
// Run ONLY by `mootx01 upgrade` — Bob's ruling makes upgrade the sole
// migration vehicle: no detection or prompting lives anywhere else (not
// serve, not install, not the App, not an MCP tool).
//
// Design invariant, inherited from EstateEncryptionMigrator:
//
//   EVERY FAILURE PATH LEAVES A WORKING ESTATE AT THE CANONICAL PATH.
//
// Met without a clone → verify → swap shape because filling two columns is
// per-row atomic: each UPDATE sets searchProjection and
// searchProjectionVersion together, so the row is always in one of two
// readable shapes (empty/empty or projection/version). A crash mid-run is
// completed by the next run. Idempotence: rows whose
// searchProjectionVersion already equals the target version are skipped —
// a second run over a fully-projected estate reports scanned: 0.
//
// Alias note: the build function is called with aliases:[] for all backfilled
// rows. The aliases a fresh extraction would have computed are not stored in
// any column and cannot be recovered. A backfilled fact matches subject,
// predicate, and object tokens but not alias synonyms — it ranks slightly
// below a freshly extracted fact but is visible to recall.

import Foundation
import PersistenceKit

/// The backfill. Stateless; all evidence comes from the estate itself plus
/// the injected build and version parameters.
public enum KGFactSearchProjectionBackfill {

    public static func run(
        storage: any Storage,
        buildProjection: @Sendable (String, String, String) -> String,
        projectionVersion: String,
        now: Date
    ) async throws -> KGFactSearchProjectionBackfillReport {
        let store = try await DrawerStore(storage: storage, now: now)

        let facts = try await store.allKGFactsIncludingRetired()

        var report = KGFactSearchProjectionBackfillReport()
        for fact in facts {
            guard fact.searchProjectionVersion != projectionVersion else { continue }
            report.scanned += 1

            let projection = buildProjection(fact.subject, fact.predicate, fact.object)

            _ = try await storage.rowStore.update(
                table: "kg_facts",
                values: [
                    "searchProjection": .text(projection),
                    "searchProjectionVersion": .text(projectionVersion),
                ],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)))
            report.updated += 1
        }
        return report
    }
}
