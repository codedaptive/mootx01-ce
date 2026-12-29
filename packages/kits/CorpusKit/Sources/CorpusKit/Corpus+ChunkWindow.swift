// Corpus+ChunkWindow.swift
//
// Chunk windows for batch ingest: stamp a window, write it in one
// transaction, and fold the committed window into the actor's state.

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
    /// Split each item outside the estate clock lock, then allocate its stamps
    /// in item order before the window's transaction block.
    func chunkWindow(
        _ items: ArraySlice<(text: String, sourceID: String, now: Date)>
    ) async throws -> [(sourceID: String, now: Date, chunks: [Chunk])] {
        var window: [(sourceID: String, now: Date, chunks: [Chunk])] = []
        for item in items {
            let frontier = try await erasureStore.erasureStamp(sourceID: item.sourceID)
            if let frontier { estateClock.raise(atLeast: frontier) }
            let split = Chunker.split(text: item.text, sourceID: item.sourceID, erasureFrontier: frontier)
            _ingestAttemptObserver?(item.sourceID)
            window.append((item.sourceID, item.now, try estateClock.stampChunks(split, now: item.now)))
        }
        return window
    }

    /// Write one chunked window in ONE transaction block: reactivate each
    /// source, insert its chunks idempotently, and index them into the durable
    /// InvertedIndexStore, every write through the block's own handle so the
    /// window is one transaction on every backend. Returns new and indexable
    /// canonical chunks separately, one array per input item including empty
    /// items. A live duplicate is in neither set; soft removal may reactivate
    /// a held canonical row without counting it as a new insert.
    ///
    /// Another task's write waits for the block to end instead of joining it
    /// (PERSISTENCEKIT_SPEC B-2a). The block runs off this actor, so it
    /// touches no actor state.
    func writeChunkWindow(
        _ window: [(sourceID: String, now: Date, chunks: [Chunk])]
    ) async throws -> (inserted: [[Chunk]], indexed: [[Chunk]]) {
        let bundleStore = bundleStore
        let removedSourceStore = removedSourceStore
        let invertedIndex = invertedIndex
        let canonical: (inserted: [[Chunk]], indexed: [[Chunk]], changes: [KeywordPostingsChange])
        await invertedIndex.beginWrites()
        do {
            canonical = try await storage.transaction { txn in
                var changes = [KeywordPostingsChange]()
                var inserted: [[Chunk]] = []
                var indexed: [[Chunk]] = []
                for entry in window {
                    let canonical = try await bundleStore.insertForIngest(entry.chunks, now: entry.now, rows: txn.rowStore)
                    if !entry.chunks.isEmpty { try await removedSourceStore.clearRemoved(entry.sourceID, into: txn.rowStore) }
                    inserted.append(canonical.inserted)
                    indexed.append(canonical.indexed)
                    for chunk in canonical.indexed {
                        changes.append(try await invertedIndex.index(
                            itemID: chunk.id.uuidString,
                            tokens: CorpusDefaultTokenizer()
                                .keywordTokens(chunk.text),
                            into: txn.rowStore
                        ))
                    }
                }
                return (inserted, indexed, changes)
            }
        } catch {
            await invertedIndex.abandonWrites()
            throw error
        }
        await invertedIndex.commitWrites(canonical.changes)
        return (canonical.inserted, canonical.indexed)
    }

    /// Fold a committed window into this actor's in-memory state: the
    /// chunk → source map for every chunk, and the maintained counts for
    /// the NEWLY-inserted chunks only, in item order. Runs only after the
    /// window's transaction commits, so a rolled-back window leaves both
    /// untouched. The counts are persisted once at the batch boundary.
    func recordCommittedWindow(_ chunks: [[Chunk]], inserted: [[Chunk]]) {
        for chunk in chunks.joined() {
            chunkSourceMap[chunk.id] = chunk.sourceID
        }
        for insertedChunks in inserted {
            foldChunksIntoCounts(insertedChunks)
        }
    }
}
