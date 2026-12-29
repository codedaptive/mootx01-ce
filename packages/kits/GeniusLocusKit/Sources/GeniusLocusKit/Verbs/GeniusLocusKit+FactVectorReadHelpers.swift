// GeniusLocusKit+FactVectorReadHelpers.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

// MARK: - Internal helpers

extension GeniusLocusKit {
    /// The model whose span rows the fact reads use: the registered span
    /// encoder's, else the estate's active `encoder_models` row, else nil.
    func factVectorModelID(_ handle: EstateHandle) async throws -> String? {
        if let registered = registeredSpanEncoder(for: handle)?.spec.modelID { return registered }
        guard registry[handle] != nil, let storage = storages[handle] else { return nil }
        return try await EncoderModelStore(storage: storage).active()?.modelID
    }

    /// Ids of the drawers the estate's default recall returns for `filter`
    /// (currently believed, default sensitivity ceiling) whose bit 27 is
    /// set, in recall order, each once. The read is LocusKit's own recall at
    /// bitmap hydration with an unbounded limit, so every visible drawer is
    /// considered; a degraded read throws rather than score a partial set.
    /// `now` is the calling verb's instant, passed to LocusKit's recall.
    func spanIndexedReadableDrawerIDs(_ handle: EstateHandle, filter: [Filter], now: Date) async throws -> [String] {
        let estate = try estate(for: handle)
        let stream = await estate.recall(RecallFrame(
            filterChain: filter, hydrationLevel: .bitmapOnly, limit: Int.max), now: now)
        guard stream.degradedStages.isEmpty else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "fact read: drawer recall degraded (\(stream.degradedStages.joined(separator: ", ")))")
        }
        var seen: Set<String> = []
        var ids: [String] = []
        for await page in stream {
            for drawer in page.rows where drawer.isSpanIndexed && seen.insert(drawer.id).inserted {
                ids.append(drawer.id)
            }
        }
        return ids
    }

    static func vectorMatch(_ fact: KGFact, score: Float, half: FactHalf) -> FactVectorMatch {
        FactVectorMatch(factID: fact.id, subject: fact.subject, predicate: fact.predicate,
                        object: fact.object, sourceDrawerID: fact.sourceDrawerID,
                        score: score, half: half)
    }

    /// Score descending, fact id ascending (UTF-8 bytes), first `limit`.
    static func ranked(_ matches: [FactVectorMatch], limit: Int) -> [FactVectorMatch] {
        Array(matches.sorted {
            FactVectorScoring.ranks(($0.score, $0.factID), before: ($1.score, $1.factID))
        }.prefix(limit))
    }

    /// A UUID whose last eight bytes are `position` big-endian: a document
    /// key for the read-time BM25 index, unique per fact within one read.
    static func positionalUUID(_ position: Int) -> UUID {
        let p = UInt64(position)
        return UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0,
                           UInt8(truncatingIfNeeded: p >> 56), UInt8(truncatingIfNeeded: p >> 48),
                           UInt8(truncatingIfNeeded: p >> 40), UInt8(truncatingIfNeeded: p >> 32),
                           UInt8(truncatingIfNeeded: p >> 24), UInt8(truncatingIfNeeded: p >> 16),
                           UInt8(truncatingIfNeeded: p >> 8), UInt8(truncatingIfNeeded: p)))
    }
}
