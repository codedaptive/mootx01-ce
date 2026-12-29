// Corpus+ingestBatchImportSharded.swift
//
// The sharded body of the import-only batch ingest (`ingestBatchImportSharded`).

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
    /// The sharded import body — see `ingestBatchImport`.
    func ingestBatchImportSharded(
        _ items: [(text: String, sourceID: String, now: Date)],
        sqlite: SQLiteStorage,
        estateURL: URL
    ) async throws {
        let estateDir = estateURL.deletingLastPathComponent()
        let configuration = sqlite.configuration

        // Estate db stem stamps every shard name so two estates sharing one
        // directory can never collide on a shard path.
        let estateStem = estateURL.deletingPathExtension().lastPathComponent
        let shardPrefix = "import-shard-\(estateStem)-"

        // Sweep stale shards from a CRASHED prior import of THIS estate (the
        // prefix carries the estate stem, so other estates' live shards in a
        // shared directory are never touched). Safe under the import drain
        // lease, which serializes imports per estate; a concurrent same-estate
        // import is a caller bug that SQLiteShard's exclusive create surfaces.
        if let entries = try? FileManager.default.contentsOfDirectory(
            at: estateDir, includingPropertiesForKeys: nil) {
            for file in entries where file.lastPathComponent.hasPrefix(shardPrefix) {
                try? FileManager.default.removeItem(at: file)
            }
        }

        // Parallel workers only split + tokenize + shard-write per slice. Chunk
        // IDs include held erasure frontiers, not allocated chunk stamps; the writer stamps in item
        // order using each item's instant, independently of worker scheduling.
        // Each task owns one estate-stamped shard file (exclusive create).
        var heldFrontiers: [String: HLC] = [:]
        for source in Set(items.map(\.sourceID)).sorted() {
            let frontier = try await erasureStore.erasureStamp(sourceID: source)
            heldFrontiers[source] = frontier
            if let frontier { estateClock.raise(atLeast: frontier) }
        }
        let frontiers = heldFrontiers
        var slices: [[(text: String, sourceID: String, now: Date)]] = []
        var start = 0
        while start < items.count {
            let end = min(start + Self.importShardItems, items.count)
            slices.append(Array(items[start..<end]))
            start = end
        }
        typealias WorkerOut = (
            index: Int,
            shardURL: URL?,
            perItem: [(sourceID: String, chunks: [Chunk])],
            postings: [(itemID: String, tf: [String: Int], docLen: Int)]
        )
        let outs: [WorkerOut] = try await withThrowingTaskGroup(of: WorkerOut.self) { group in
            for (i, slice) in slices.enumerated() {
                group.addTask {
                    let shardURL = estateDir.appendingPathComponent("\(shardPrefix)s\(i).sqlite")
                    let shard = try SQLiteShard(url: shardURL, configuration: configuration)
                    try shard.exec(
                        """
                        CREATE TABLE IF NOT EXISTS iix_termfreqs (
                            term     TEXT NOT NULL,
                            item_id  TEXT NOT NULL,
                            freq     INTEGER NOT NULL,
                            PRIMARY KEY (term, item_id)
                        );
                        CREATE TABLE IF NOT EXISTS iix_doclens (
                            item_id  TEXT NOT NULL PRIMARY KEY,
                            length   INTEGER NOT NULL
                        );
                        """)
                    var perItem: [(sourceID: String, chunks: [Chunk])] = []
                    var postings: [(itemID: String, tf: [String: Int], docLen: Int)] = []
                    var tfRows: [(term: String, itemID: String, freq: Int64)] = []
                    var lenRows: [(itemID: String, len: Int64)] = []
                    let tokenizer = CorpusDefaultTokenizer()
                    for item in slice {
                        let chunks = Chunker.split(text: item.text, sourceID: item.sourceID,
                                                   erasureFrontier: frontiers[item.sourceID])
                        for chunk in chunks {
                            let tokens = tokenizer.keywordTokens(chunk.text)
                            guard !tokens.isEmpty else { continue }
                            var tf = [String: Int]()
                            for t in tokens { tf[t, default: 0] += 1 }
                            let itemID = chunk.id.uuidString
                            for (term, freq) in tf {
                                tfRows.append((term, itemID, Int64(freq)))
                            }
                            lenRows.append((itemID, Int64(tokens.count)))
                            postings.append((itemID, tf, tokens.count))
                        }
                        perItem.append((item.sourceID, chunks))
                    }
                    // Sorted before insert so the shard b-tree builds in append
                    // order and the merge's ORDER BY is a straight index scan.
                    tfRows.sort { ($0.term, $0.itemID) < ($1.term, $1.itemID) }
                    lenRows.sort { $0.itemID < $1.itemID }
                    try shard.insert(
                        table: "iix_termfreqs",
                        columns: ["term", "item_id", "freq"],
                        rows: tfRows.map { [.text($0.term), .text($0.itemID), .int($0.freq)] })
                    try shard.insert(
                        table: "iix_doclens",
                        columns: ["item_id", "length"],
                        rows: lenRows.map { [.text($0.itemID), .int($0.len)] })
                    shard.close()
                    return (i, shardURL, perItem, postings)
                }
            }
            var collected: [WorkerOut] = []
            for try await out in group { collected.append(out) }
            return collected.sorted { $0.index < $1.index }
        }

        // Single writer, stamping phase: every item's chunks are stamped from the
        // estate's shared chunk clock, in item order at the item's instant, before
        // any bundle window is written. A refusal here (counterExhausted) leaves
        // the estate without any of this import's bundle rows or merged postings;
        // the worker shard files stay behind for the next import's sweep.
        let allItems: [(sourceID: String, chunks: [Chunk])] = outs.flatMap { $0.perItem }
        let stamped = try allItems.indices.map { index in
            let item = allItems[index]
            _ingestAttemptObserver?(item.sourceID)
            return (sourceID: item.sourceID,
                    now: items[index].now,
                    chunks: try estateClock.stampChunks(item.chunks, now: items[index].now))
        }

        // Bundle windows: bundle rows through the estate connection, committed
        // per commitChunkItems, each window with the serial path's reactivation,
        // source-map and maintained-count side effects. Keyword postings are not
        // in these windows: they are merged from the shards after the last one.
        let bundleStore = bundleStore
        let removedSourceStore = removedSourceStore
        let invertedIndex = invertedIndex
        var indexedIDs = Set<UUID>()
        var offset = 0
        while offset < stamped.count {
            let end = min(offset + Self.commitChunkItems, stamped.count)
            let window = Array(stamped[offset..<end])
            // One block per window. Another task's write waits for it to end
            // instead of joining it, and every write goes through the block's
            // own handle, so the window is atomic on every backend
            // (PERSISTENCEKIT_SPEC B-2a). The block is @Sendable and runs off
            // this actor, so it only writes; the actor's source map and counts
            // are folded after it commits.
            let canonical: (inserted: [[Chunk]], indexed: [[Chunk]], changes: [KeywordPostingsChange])
            await invertedIndex.beginWrites()
            do {
                canonical = try await storage.transaction { txn in
                    var changes = [KeywordPostingsChange]()
                    var inserted: [[Chunk]] = []
                    var indexed: [[Chunk]] = []
                    for (sourceID, now, chunks) in window {
                        let canonical = try await bundleStore.insertForIngest(chunks, now: now, rows: txn.rowStore)
                        if !chunks.isEmpty { try await removedSourceStore.clearRemoved(sourceID, into: txn.rowStore) }
                        inserted.append(canonical.inserted)
                        indexed.append(canonical.indexed)
                        let newIDs = Set(canonical.inserted.map(\.id))
                        for chunk in canonical.indexed where !newIDs.contains(chunk.id) {
                            changes.append(try await invertedIndex.index(itemID: chunk.id.uuidString,
                                tokens: CorpusDefaultTokenizer().keywordTokens(chunk.text), into: txn.rowStore))
                        }
                    }
                    return (inserted, indexed, changes)
                }
            } catch {
                await invertedIndex.abandonWrites()
                throw error
            }
            await invertedIndex.commitWrites(canonical.changes)
            indexedIDs.formUnion(canonical.inserted.joined().map(\.id))
            recordCommittedWindow(canonical.indexed, inserted: canonical.inserted)
            offset = end
        }

        var mergedIDs = Set<UUID>()
        for out in outs {
            let postings = out.postings.filter { posting in
                guard let id = UUID(uuidString: posting.itemID), indexedIDs.contains(id) else { return false }
                return mergedIDs.insert(id).inserted
            }
            if let shardURL = out.shardURL, !postings.isEmpty {
                try await invertedIndex.mergeShard(url: shardURL, items: postings, using: sqlite)
            }
            if let shardURL = out.shardURL { SQLiteShard.removeFile(at: shardURL) }
        }
        // NO bootstrap train, NO embed — `reindex` trains on the full corpus and
        // embeds every chunk ONCE after coverage completes.
        for item in items { refusedIngest[item.sourceID] = nil }
    }
}
