// SubSpanScoring+Score.swift
//
// `SubSpanScoring.score`: the budgeted max-cosine pass over a candidate set.

import Foundation
import SynapseKit

extension SubSpanScoring {

    // MARK: - Primary scoring entry point

    /// Compute sub-span max-cosine scores for a candidate set under a budget.
    ///
    /// For each candidate content ID in `candidateIDs`, in that order:
    ///   1. Resolves `effectiveDenseText` via `source.records(for:)`.
    ///   2. Cuts the text at `budget.maxRecordBytes` on a scalar boundary.
    ///   3. Segments the text into token-window sub-spans using the
    ///      alphanumeric-run rule (cross-port identical; see `subSpanRanges`).
    ///   4. Embeds each sub-span via `provider.embedFloat` while the aggregate
    ///      window budget lasts.
    ///   5. Computes cosine similarity against the pre-embedded `query`.
    ///   6. Returns the MAX cosine across the embedded sub-spans, normalized to
    ///      [0,1] using `(cosine + 1) / 2` — the same convention as the dense lane.
    ///
    /// Candidates absent from the source, candidates where `embedFloat` returns
    /// an empty vector, and candidates whose text has no alphanumeric tokens are
    /// not included in the result scores (they contribute 0.0 implicitly). A
    /// candidate the budget reached only partway is scored over the windows it
    /// got; a candidate the budget did not reach at all is listed in
    /// `unscoredIDs`.
    ///
    /// - Parameters:
    ///   - query: The query text. Embedded once via `provider.embedFloat`.
    ///   - candidateIDs: Content IDs in priority order: the budget serves the
    ///     front of the array first.
    ///   - source: The content source used to resolve `effectiveDenseText`.
    ///   - provider: The embedding provider for both query and sub-span vectors.
    ///   - windowTokens: Tokens per sub-span window (default 32).
    ///   - overlapTokens: Token overlap between windows (default 8).
    ///   - budget: The per-record byte cap and the aggregate window budget.
    /// - Returns: The scores, the truncation flag, the unscored ids and the
    ///   window count.
    public static func score(
        query: String,
        candidateIDs: [CorpusContentID],
        source: any CorpusContentSource,
        provider: any EmbeddingProvider,
        windowTokens: Int = defaultWindowTokens,
        overlapTokens: Int = defaultOverlapTokens,
        budget: SubSpanBudget = .default
    ) async -> SubSpanScoringOutcome {
        guard !query.isEmpty, !candidateIDs.isEmpty else { return .empty }

        // Embed the query once. If the provider has no float lane, return empty.
        let queryVec: [Float]
        do {
            let result = try await provider.embedFloat(query)
            guard !result.isEmpty else { return .empty }
            queryVec = result
        } catch {
            // Provider opted out (embedFloatVocabMiss, or structural opt-out).
            return .empty
        }

        // Batch-resolve content records to get effectiveDenseText.
        // Uses the default N-serial fallback when the source doesn't override;
        // SQL-backed sources (CorpusDocumentStore, GLK adapter) provide a single
        // WHERE…IN query override.
        let records: [CorpusContentID: CorpusContentRecord]
        do {
            records = try await source.records(for: candidateIDs)
        } catch {
            return .empty
        }

        // The candidate array, not the record dictionary, drives the walk: the
        // dictionary has no order, and the budget must reach the caller's
        // first candidates first.
        var outcome = SubSpanScoringOutcome()
        outcome.scores.reserveCapacity(records.count)
        for id in candidateIDs {
            guard let record = records[id] else { continue }
            let text = cappedText(record.effectiveDenseText, maxBytes: budget.maxRecordBytes)
            guard !text.isEmpty else { continue }
            if outcome.windowsEmbedded >= budget.maxWindows {
                // Budget exhausted by an earlier candidate: this one keeps its
                // stored signals. The ranges are not computed; the text is
                // non-empty, which is the condition the caller can act on.
                outcome.truncated = true
                outcome.unscoredIDs.append(id)
                continue
            }

            let ranges = subSpanRanges(
                text: text, windowTokens: windowTokens, overlapTokens: overlapTokens)
            guard !ranges.isEmpty else { continue }

            var maxNorm: Float = 0.0
            var embeddedHere = 0
            let utf8 = text.utf8
            for (spanStart, spanLength) in ranges {
                if outcome.windowsEmbedded >= budget.maxWindows {
                    outcome.truncated = true
                    break
                }
                // Extract the sub-span text from UTF-8 byte offsets.
                guard spanStart >= 0, spanStart + spanLength <= utf8.count else { continue }
                let lo = utf8.index(utf8.startIndex, offsetBy: spanStart)
                let hi = utf8.index(lo, offsetBy: spanLength)
                guard let spanText = String(utf8[lo..<hi]) else { continue }

                outcome.windowsEmbedded += 1
                embeddedHere += 1
                let spanVec: [Float]
                do {
                    let result = try await provider.embedFloat(spanText)
                    guard !result.isEmpty else { continue }
                    spanVec = result
                } catch {
                    continue
                }

                let cosine = cosineSimilarity(queryVec, spanVec)
                // Normalize cosine ∈ [−1, 1] to [0, 1]: same convention as the
                // dense lane in RecallDirector (`(similarity + 1) / 2`).
                let norm = max(0, min(1, (cosine + 1) / 2))
                if norm > maxNorm { maxNorm = norm }
            }
            if embeddedHere == 0 {
                outcome.unscoredIDs.append(id)
                continue
            }
            if maxNorm > 0 { outcome.scores[id] = maxNorm }
        }
        return outcome
    }
}
