// Corpus+SubSpan.swift
//
// Sub-span max-cosine scoring (`scoreSubSpans`) and the dense-lane probe (`supportsFloat`).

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
    // MARK: - Sub-span max-cosine scoring

    /// Compute sub-span max-cosine scores for a source ID set under a budget.
    ///
    /// Fetches every chunk of each source via `BundleStore.chunksForSource`,
    /// concatenates them into a single body, cuts the body at
    /// `budget.maxRecordBytes` on a scalar boundary, segments it into
    /// token-window sub-spans (alphanumeric-run rule, cross-port identical),
    /// and scores the sub-spans while the aggregate window budget lasts
    /// (`SubSpanBudget`). Sources are visited in the caller's order.
    ///
    /// Uses the DEFAULT slot's provider. Sub-span vectors are computed on the
    /// fly and DISCARDED — zero persistence.
    ///
    /// For the `CorpusContentEngine` surface (GLK's path), use
    /// `CorpusContentEngine.scoreSubSpans(query:candidateIDs:budget:)` which
    /// resolves `effectiveDenseText` via the canonical `CorpusContentSource`
    /// protocol (supports both standalone and attached modes, including the
    /// dual-text dense-composition capability).
    ///
    /// - Parameters:
    ///   - query: The query text.
    ///   - sourceIDs: Source IDs in priority order.
    ///   - budget: The work bound (default `SubSpanBudget.default`).
    /// - Returns: The scores (max-cosine ∈ [0,1] per scored source), the
    ///   truncation flag, the unscored ids and the window count.
    public func scoreSubSpans(
        query: String,
        sourceIDs: [String],
        budget: SubSpanBudget = .default
    ) async -> SubSpanScoringOutcome {
        guard !query.isEmpty, !sourceIDs.isEmpty else { return .empty }

        // Embed the query once via the default provider.
        let queryVec: [Float]
        do {
            let result = try await defaultProvider.embedFloat(query)
            guard !result.isEmpty else { return .empty }
            queryVec = result
        } catch {
            return .empty
        }

        var outcome = SubSpanScoringOutcome()
        outcome.scores.reserveCapacity(sourceIDs.count)
        for sourceID in sourceIDs {
            // Retrieve all chunks for this source and concatenate into one body.
            let chunks: [Chunk]
            do {
                chunks = try await bundleStore.chunksForSource(sourceID)
            } catch {
                continue
            }
            guard !chunks.isEmpty else { continue }
            // Concatenate chunk text in chunk order (start-offset ascending).
            // The full concatenated text is the scoring surface, mirroring what
            // the ingest path stored.
            let body = SubSpanScoring.cappedText(
                chunks
                    .sorted { $0.startOffset < $1.startOffset }
                    .map(\.text)
                    .joined(separator: " "),
                maxBytes: budget.maxRecordBytes)
            guard !body.isEmpty else { continue }
            if outcome.windowsEmbedded >= budget.maxWindows {
                // Budget exhausted by an earlier source: this one keeps its
                // stored signals.
                outcome.truncated = true
                outcome.unscoredIDs.append(sourceID)
                continue
            }

            let ranges = SubSpanScoring.subSpanRanges(
                text: body,
                windowTokens: SubSpanScoring.defaultWindowTokens,
                overlapTokens: SubSpanScoring.defaultOverlapTokens)
            guard !ranges.isEmpty else { continue }

            var maxNorm: Float = 0.0
            var embeddedHere = 0
            let utf8 = body.utf8
            for (spanStart, spanLength) in ranges {
                if outcome.windowsEmbedded >= budget.maxWindows {
                    outcome.truncated = true
                    break
                }
                guard spanStart >= 0, spanStart + spanLength <= utf8.count else { continue }
                let lo = utf8.index(utf8.startIndex, offsetBy: spanStart)
                let hi = utf8.index(lo, offsetBy: spanLength)
                guard let spanText = String(utf8[lo..<hi]) else { continue }
                outcome.windowsEmbedded += 1
                embeddedHere += 1
                let spanVec: [Float]
                do {
                    let result = try await defaultProvider.embedFloat(spanText)
                    guard !result.isEmpty else { continue }
                    spanVec = result
                } catch {
                    continue
                }
                let cosine = SubSpanScoring.cosineSimilarity(queryVec, spanVec)
                let norm = max(0, min(1, (cosine + 1) / 2))
                if norm > maxNorm { maxNorm = norm }
            }
            if embeddedHere == 0 {
                outcome.unscoredIDs.append(sourceID)
                continue
            }
            if maxNorm > 0 { outcome.scores[sourceID] = maxNorm }
        }
        return outcome
    }

    /// Whether this corpus's DEFAULT signal supports the dense float lane
    /// True when `embedFloat` returns a vector rather than throwing
    /// the opt-out error. Probes with a single non-empty token so the answer
    /// reflects provider capability, not input. The GLK dense lane checks this
    /// (via a non-empty `floatNearest`) before fusing the dense column.
    public var supportsFloat: Bool {
        get async {
            ((try? await defaultProvider.embedFloat("x")) ?? []).isEmpty == false
        }
    }
}
