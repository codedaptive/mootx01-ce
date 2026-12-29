// DrawerStore+AllDrawers.swift
//
// `allDrawers` with filters and paging.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Bounded, optionally no-blob corpus scan ordered by eventTime, content,
    /// then id, in `direction`.
    ///
    /// This is the performance-critical path for the recall locus lane:
    ///
    ///   - `hydrationLevel` controls whether the `content` blob is fetched.
    ///     At `.structured` or `.bitmapOnly` the query projects away the
    ///     `content` column (identical to the `getDrawers(ids:hydrationLevel:)`
    ///     structured projection) — the blob is never read from storage.
    ///     At `.full` all columns are selected, identical to `allDrawers()`.
    ///
    ///   - `limit` caps how many rows SQLite materialises. When non-nil the
    ///     query applies `LIMIT limit` at the storage tier, so the database
    ///     stops scanning after it has produced that many rows. This is the
    ///     candidate-cap mechanism: recall only needs the first N rows in
    ///     event-time order; fetching the whole estate and discarding the tail
    ///     is O(N_estate), this is O(min(N_estate, limit)).
    ///
    ///   - `direction` controls the `ORDER BY` direction for all three sort keys.
    ///     Defaults to `.ascending` (oldest-first) for callers that do not pass
    ///     this parameter. The recall path passes `.descending` so the bounded
    ///     256-row candidate window retains
    ///     the NEWEST drawers by event time; without this, estates with >256
    ///     drawers silently exclude every drawer whose event time falls after
    ///     the 256th-oldest.
    ///
    ///     **Deterministic total order:** the query uses `(eventTime, content,
    ///     id)` as a compound sort key, all three in `direction`. `id` is the
    ///     declared TEXT primary key of the drawers table, present in SQLite,
    ///     PostgreSQL and InMemory backends, so the order is portable and
    ///     deterministic. Rows equal on event time and content are broken by
    ///     `id`, so the DESC result is the exact reverse of the ASC result for
    ///     any fixed dataset.
    ///
    /// Telemetry: emits `locuskit.drawer.query_latency_ms` and
    /// `locuskit.drawer.query_result_count` (tag: query="all") when
    /// monitoring is enabled.
    public func allDrawers(
        hydrationLevel: HydrationLevel,
        limit: Int?,
        direction: OrderDirection = .ascending
    ) async throws -> [Drawer] {
        let startTs = Date().timeIntervalSince1970
        // No-blob projection for the structured/bitmap tiers; full read for `.full`.
        // Mirrors the same column set used by `getDrawers(ids:hydrationLevel:)`.
        let columns: [String]?
        switch hydrationLevel {
        case .structured, .bitmapOnly:
            columns = Self.structuredDrawerColumns
        case .full:
            columns = nil
        }
        // Use querySkipCorrupt so rows with corrupt timestamp columns (e.g.
        // a poison filedAt like "+58432-..." from a Vault import where a
        // millisecond epoch was stored where seconds were expected) are skipped
        // at the storage cursor level and do not abort the entire corpus scan.
        //
        // Compound sort key: (eventTime, content, id) in `direction` — a
        // deterministic total order; DESC is exactly reverse(ASC).
        // CONTENT is the tie key (LOCUSKIT_SPEC § 5, Corpus scan order):
        // `id` is a UUID minted fresh per estate
        // build, so an id tie-break would make two estates built from the same
        // data order time-tied rows differently — a batch import can give
        // every row ONE instant, so the entire candidate order would be
        // build-dependent. Content is identical across builds. `id` orders
        // only identical-content duplicates, whose mutual order carries no
        // meaning. All clauses share `direction` so reversal stays exact.
        let (rows, _) = try await storage.rowStore.querySkipCorrupt(
            table: "drawers",
            where: nil,
            orderBy: [
                OrderClause(column: Column(table: "drawers", name: "eventTime"), direction: direction),
                OrderClause(column: Column(table: "drawers", name: "content"), direction: direction),
                OrderClause(column: Column(table: "drawers", name: "id"), direction: direction),
            ],
            limit: limit.map { $0 }, offset: nil, columns: columns
        )
        let result = try decodeDrawerRowsResilient(rows, scan: "allDrawers(hydrationLevel:limit:direction:)")
        // query="all" labels this as the full-corpus path.
        // This is the most expensive drawer read and the one most worth
        // monitoring for latency regression in large estates.
        emitDrawerQuery(
            start: startTs, end: Date().timeIntervalSince1970,
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "all"
        )
        return result
    }

    /// Full-corpus scan ordered by eventTime, content, then id, including
    /// tombstoned rows.
    ///
    /// Telemetry: emits `locuskit.drawer.query_latency_ms` and
    /// `locuskit.drawer.query_result_count` (tag: query="all") when
    /// monitoring is enabled.
    public func allDrawers() async throws -> [Drawer] {
        try await allDrawers(hydrationLevel: .full, limit: nil)
    }
}
