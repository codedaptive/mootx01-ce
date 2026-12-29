// Corpus+IngestBatchImport.swift
//
// The import-only batch ingest (`ingestBatchImport`), its shard size and its serial body.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// IMPORT-ONLY batch ingest — the DISCRETE bulk-import drain path, kept
    /// separate from `ingestBatch` (which the near-realtime daily-driving encode
    /// drain uses for live captures). Does ONLY split + estate-clock stamp +
    /// bundle + BM25 + source-map + maintained-counts fold (Phase 1 of
    /// `ingestBatch`). It does
    /// NOT bootstrap-train the basis (the batch first-basis bootstrap) and does NOT embed (Phase 2): a
    /// bulk import retrains the basis on the WHOLE corpus and embeds every chunk
    /// ONCE at the end (`reindex`), so the encode drain's embed-now /
    /// train-as-you-go work — correct for a single live capture — is pure
    /// repeated waste for an import.
    func ingestBatchImport(_ items: [(text: String, sourceID: String, now: Date)]) async throws {
        guard !items.isEmpty else { return }
        // SHARDED PIPELINE (durable SQLite estates): parallelize the
        // compute AND the postings writes, serialize only the estate writer.
        // Workers split + tokenize their slice OFF the actor and write its BM25
        // postings into a PRIVATE shard file beside the estate (same install
        // key — SQLiteShard applies it from the estate configuration, inside
        // the kit); the single writer then stamps every item's chunks from the
        // estate's shared chunk clock in item order, writes the bundle rows in
        // commitChunkItems windows, and finally folds each shard in with ONE
        // attach + sorted INSERT..SELECT (SQLiteStorage.mergeShard). A stamp
        // refusal comes before the first window, so it writes nothing.
        // Every `.sqlite` backend estate takes this path, whatever the item
        // count; the serial per-item path serves every other estate.
        if let sqlite = storage as? SQLiteStorage,
           let estateURL = sqlite.configuration.backend.sqliteURLForShards {
            try await ingestBatchImportSharded(items, sqlite: sqlite, estateURL: estateURL)
            return
        }
        try await ingestBatchImportSerial(items)
    }

    /// Items per import shard worker. Fixed (not count/cores) so a 10k pass
    /// yields more shards than cores — better load balancing (same rationale as
    /// the re-embed batch size).
    static let importShardItems = 2500

    /// The serial import body that `ingestBatchImport` takes on every estate
    /// the sharded body cannot serve: any storage that is not a `SQLiteStorage`
    /// with a file URL for shards (`sqliteURLForShards`), such as InMemory and
    /// PostgreSQL.
    ///
    /// In item order, `commitChunkItems` items at a time: stamps each window's
    /// chunks from the estate's shared chunk clock (`chunkWindow`, which writes
    /// nothing when a stamp is refused), writes the window's bundle rows and BM25
    /// postings in one transaction (`writeChunkWindow`), and records the
    /// committed window. A refusal in a later window leaves the earlier windows
    /// committed. Like the sharded path it trains nothing and embeds nothing.
    private func ingestBatchImportSerial(_ items: [(text: String, sourceID: String, now: Date)]) async throws {
        var offset = 0
        while offset < items.count {
            let end = min(offset + Self.commitChunkItems, items.count)
            let window = try await chunkWindow(items[offset..<end])
            let canonical = try await writeChunkWindow(window)
            recordCommittedWindow(canonical.indexed, inserted: canonical.inserted)
            offset = end
        }
        // NO bootstrap train, NO embed — `reindex` trains on the full corpus and
        // embeds every chunk ONCE after coverage completes (it also persists the
        // maintained counts at that boundary).
        for item in items { refusedIngest[item.sourceID] = nil }
    }
}
