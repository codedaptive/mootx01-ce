// GeniusLocusKit+factsMatchingText.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {
    /// The lexical read: CorpusKit's BM25 (`BM25Index`, default parameters,
    /// the canonical keyword tokenizer) built at read time over every
    /// visible fact's `searchProjection`, falling back to the whole fact
    /// (`subject + " " + predicate + " " + object`) for a fact whose
    /// projection is empty, so a hand-filed fact (no extraction metadata)
    /// is found by its subject as well as its predicate and object.
    /// Facts with no query term score nothing and are absent. Best first,
    /// ties by fact id ascending (UTF-8 byte order); `[]` for `limit <= 0`
    /// or a text with no keyword token.
    ///
    /// No SQLite FTS: the SQLite backend encrypts content at rest (an FTS
    /// table would hold plaintext tokens) and the InMemory and PostgreSQL
    /// backends have none, so the product's own lexical engine is the one
    /// read every backend uses.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func factsMatchingText(_ handle: EstateHandle, text: String, limit: Int) async throws -> [FactLexicalMatch] {
        let facts = try await recallKGFacts(handle)
        let tokenizer = DeterministicTokenizer()
        let tokens = tokenizer.keywordTokens(text)
        guard limit > 0, !facts.isEmpty, !tokens.isEmpty else { return [] }
        // BM25Index keys documents by UUID; a fact id is any string, so each
        // fact gets a positional UUID for the life of this read and is mapped
        // back by it. The final order is re-derived below from score and fact
        // id, so the positional ids never decide a tie.
        let index = BM25Index(tokenizer: tokenizer)
        var factByKey: [UUID: KGFact] = [:]
        var chunks: [Chunk] = []
        for (position, fact) in facts.enumerated() {
            let key = Self.positionalUUID(position)
            factByKey[key] = fact
            let body = fact.searchProjection.isEmpty
                ? fact.subject + " " + fact.predicate + " " + fact.object
                : fact.searchProjection
            chunks.append(Chunk(
                id: key, sourceID: fact.id, startOffset: 0, length: body.count, text: body,
                hlc: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)))
        }
        await index.index(chunks)
        // k = every document, so the read ranks the whole matching set itself.
        let hits = await index.topK(chunks.count, for: tokens)
        let matches = hits.compactMap { hit -> FactLexicalMatch? in
            guard let fact = factByKey[hit.id] else { return nil }
            return FactLexicalMatch(factID: fact.id, sourceDrawerID: fact.sourceDrawerID, score: Double(hit.score))
        }
        return Array(matches.sorted {
            if $0.score != $1.score { return $0.score > $1.score }
            return $0.factID.utf8.lexicographicallyPrecedes($1.factID.utf8)
        }.prefix(limit))
    }
}
