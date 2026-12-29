// CorpusContentEngine+ReindexKeywords.swift
// Rebuilds the BM25 keyword index alone.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// What a keyword-only reindex (`reindexKeywords()`) did.
    public struct KeywordReindexReport: Sendable, Equatable {
        /// Records whose BM25 document was rebuilt.
        public let reindexed: Int
        /// Checkpointed content IDs the source no longer answers (left as they are).
        public let missing: Int
        public init(reindexed: Int, missing: Int) {
            self.reindexed = reindexed
            self.missing = missing
        }
    }

    /// Rebuild every indexed record's BM25 document, and nothing else: the
    /// keyword-only reindex (CORPUSKIT_INTERFACE § Keyword-only reindex). For
    /// each content ID with a live index checkpoint it reads the current source
    /// record and re-tokenises `lexicalIndexText` (verbatim text plus the
    /// ssc_facts supplement) into the inverted index, one storage transaction
    /// per `writeTransactionRecords` records. No embedding runs and no vector,
    /// coverage or index-state row is touched, so it repairs an estate whose
    /// keyword documents were composed without the supplement without
    /// re-importing or re-encoding anything. Idempotent: `index` replaces an
    /// item's postings, so a second pass writes the same documents. A
    /// checkpointed ID the source no longer answers is counted in `missing`
    /// and left as it is (removal belongs to the indexing paths).
    ///
    /// Takes no instant: the postings store only term frequencies and document length.
    public func reindexKeywords() async throws -> KeywordReindexReport {
        guard case .wholeContent = configuration.indexUnit else {
            throw CorpusKitError.invalidConfiguration(
                "keyword-only reindex requires the whole-content index unit")
        }
        let ids = try await indexedContentIDs()
        let batchIndex = invertedIndex
        var reindexed = 0
        var missing = 0
        for start in stride(from: 0, to: ids.count, by: Self.writeTransactionRecords) {
            let chunk = Array(ids[start..<min(start + Self.writeTransactionRecords, ids.count)])
            let records = try await source.records(for: chunk)
            var documents: [(id: CorpusContentID, tokens: [String])] = []
            documents.reserveCapacity(chunk.count)
            for id in chunk {
                guard let record = records[id] else { missing += 1; continue }
                documents.append((id: record.id, tokens: CorpusDefaultTokenizer().keywordTokens(record.lexicalIndexText)))
            }
            let slice = documents
            await batchIndex.beginWrites()
            do {
                let committed = try await storage.transaction(isolation: .serializable) { txn in
                    var changes = [KeywordPostingsChange]()
                    for document in slice {
                        changes.append(try await batchIndex.index(
                            itemID: document.id, tokens: document.tokens, into: txn.rowStore))
                    }
                    return changes
                }
                await batchIndex.commitWrites(committed)
            } catch {
                await batchIndex.abandonWrites()
                throw error
            }
            reindexed += slice.count
        }
        return KeywordReindexReport(reindexed: reindexed, missing: missing)
    }
}
