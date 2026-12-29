// CorpusContentEngine+Recall.swift
// Fused keyword and vector recall.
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
    // MARK: - Recall

    /// Hybrid recall: BM25 + binary-vector kNN on the default signal,
    /// fused via RRF, aggregated to canonical content IDs. Result identity
    /// is ALWAYS the content ID; passage mode attaches range evidence.
    /// Tombstoned content is never returned, whichever representation family
    /// still holds its vector rows.
    public func recall(
        _ query: String, limit: Int = 10, now: Date
    ) async throws -> [CorpusContentHit] {
        guard limit > 0, !query.isEmpty else { return [] }
        let provider = slots[0].provider
        let queryTokens = CorpusDefaultTokenizer().keywordTokens(query)
        // The probe is embedded once; a widened pass below reuses it.
        let probe = try await provider.embed(query)

        // Each lane fetches `candidateK` units, initially max(limit × 4, 32), saturating
        // at Int.max. Tombstoned content is dropped after aggregation, so a removed id
        // that filled the pool can hide a live one. When fewer than `limit` live ids
        // remain and a lane came back full, both lanes are re-run with k doubled.
        // A short lane ends the widening; an overflowing doubling throws storeUnavailable.
        var candidateK = CandidateWindow.initial(limit: limit, floor: 32)
        var vectorBest: [CorpusContentID: (score: Float, key: String)] = [:]
        var keywordBest: [CorpusContentID: (score: Float, key: String)] = [:]
        while true {
            let vectorMatches = try await vectorStore.findNearest(
                probe: probe, modelID: provider.modelID, limit: candidateK)
            let keywordHits = try await invertedIndex.topK(
                queryTerms: queryTokens, k: candidateK)

            // Aggregate each lane to canonical content IDs (identity rule:
            // best-unit score represents the content).
            vectorBest = [:]
            for match in vectorMatches {
                let id = IndexUnitIdentity.contentID(fromItemKey: match.itemID)
                // Hamming distance → similarity for ranking (256 − distance).
                let score = Float(256 - match.distance)
                if let existing = vectorBest[id], existing.score >= score { continue }
                vectorBest[id] = (score, match.itemID)
            }
            keywordBest = [:]
            for hit in keywordHits {
                let id = IndexUnitIdentity.contentID(fromItemKey: hit.itemID)
                if let existing = keywordBest[id], existing.score >= hit.impact { continue }
                keywordBest[id] = (hit.impact, hit.itemID)
            }

            // Tombstoned content leaves both lanes before fusion.
            let candidates = Set(vectorBest.keys).union(keywordBest.keys)
            let removed = try await removedAmong(candidates)
            for id in removed {
                vectorBest[id] = nil
                keywordBest[id] = nil
            }
            let liveCount = candidates.count - removed.count
            let laneFull = vectorMatches.count >= candidateK || keywordHits.count >= candidateK
            if liveCount >= limit || !laneFull { break }
            guard let next = CandidateWindow.doubled(candidateK) else {
                throw CorpusKitError.storeUnavailable(CandidateWindow.overflowMessage)
            }
            candidateK = next
        }

        // RRF fusion over the two per-content ranked lists (rrfK = 60,
        // deterministic ID tie-break).
        let rrfK: Double = 60
        let vectorRanked = vectorBest
            .sorted { $0.value.score != $1.value.score
                ? $0.value.score > $1.value.score : $0.key < $1.key }
            .map(\.key)
        let keywordRanked = keywordBest
            .sorted { $0.value.score != $1.value.score
                ? $0.value.score > $1.value.score : $0.key < $1.key }
            .map(\.key)
        var fused: [CorpusContentID: Double] = [:]
        for (rank, id) in vectorRanked.enumerated() {
            fused[id, default: 0] += 1.0 / (rrfK + Double(rank + 1))
        }
        for (rank, id) in keywordRanked.enumerated() {
            fused[id, default: 0] += 1.0 / (rrfK + Double(rank + 1))
        }

        let ranked = fused.sorted {
            $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key
        }.prefix(limit)

        return ranked.map { (id, score) in
            // Evidence: the best-scoring unit key for this content, when
            // it parses as a passage key (standalone passage mode only).
            let bestKey = keywordBest[id]?.key ?? vectorBest[id]?.key
            let evidence = bestKey.flatMap { IndexUnitIdentity.evidence(fromItemKey: $0) }
            return CorpusContentHit(
                id: id,
                score: Float(score),
                keywordScore: keywordBest[id]?.score,
                vectorScore: vectorBest[id]?.score,
                evidence: evidence)
        }
    }
}
