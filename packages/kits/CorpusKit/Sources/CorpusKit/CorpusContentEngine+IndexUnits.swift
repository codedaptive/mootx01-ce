// CorpusContentEngine+IndexUnits.swift
// Index units of one content row: production, replacement and keys.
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
    /// One index unit: its derived-row key plus the two text surfaces.
    ///
    /// `text` is the LEXICAL text — used for BM25 keyword tokenisation. For
    /// whole-content units it is the verbatim canonical text PLUS the
    /// `ssc_facts` supplement tokens from the `drawers.ssc_facts` column
    /// (`SSCFacts.lexicalSupplement`, schema 19: facts are pre-computed at
    /// ingest and stored in a dedicated column; the verbatim canonical text
    /// is never modified and remains the payload).
    /// `denseText` is the text the vector lanes embed. `replaceUnits`'
    /// whole-content unit carries the record's `effectiveDenseText`
    /// (denseCompositionText, else the verbatim text). A nil `denseText`
    /// falls back to `text`, which is verbatim in every unit built with nil
    /// (passage sub-spans, the float-lane recompose unit), so the ssc_facts
    /// supplement never reaches a vector.
    /// Separating the two here keeps the BM25 / dense-embedding split explicit
    /// through every downstream code path that receives an `IndexUnit`.
    package struct IndexUnit {
        package let key: String
        /// Lexical text for BM25 tokenisation; also the embed text when
        /// `denseText` is nil.
        package let text: String
        /// Dense-composition text for vector embedding. nil → use `text`.
        package let denseText: String?
        /// The text the engine passes to `embedPair`. Returns `denseText`
        /// when set, falls back to `text`.
        package var effectiveDenseText: String { denseText ?? text }
        package init(key: String, text: String, denseText: String?) {
            self.key = key; self.text = text; self.denseText = denseText
        }
    }

    /// Compute the record's index units under the configured policy,
    /// replacing durable passage rows and deleting STALE derived keys
    /// (prior units) by exact key. Returns the fresh units.
    func replaceUnits(
        for record: CorpusContentRecord, now: Date
    ) async throws -> [IndexUnit] {
        // Prior unit keys (whole-content key + any recorded passages).
        var staleKeys = try await unitKeys(for: record.id)

        let units: [IndexUnit]
        switch configuration.indexUnit {
        case .wholeContent:
            // Whole-content unit: lexical text for BM25; the record's
            // effectiveDenseText (denseCompositionText, else the verbatim
            // text) for vector embedding, so the ssc_facts supplement never
            // reaches a vector and this path embeds what the drain embeds.
            // Lexical text = verbatim + the ssc_facts supplement
            // (`lexicalIndexText`). The supplement affects TOKENISATION only;
            // the returned payload is
            // resolved from the canonical record, never from this unit.
            units = [IndexUnit(
                key: record.id,
                text: record.lexicalIndexText,
                denseText: record.effectiveDenseText)]
#if CORPUSKIT_STANDALONE_PASSAGES
        case .tokenWindows(let window, let overlap):
            let ranges = PassageProduction.passageRanges(
                text: record.text, windowTokens: window, overlapTokens: overlap)
            let utf8 = Array(record.text.utf8)
            units = ranges.map { range in
                let key = PassageProduction.passageKey(
                    contentID: record.id, revision: record.revision,
                    utf8Start: range.utf8Start, utf8Length: range.utf8Length)
                let bytes = utf8[range.utf8Start..<(range.utf8Start + range.utf8Length)]
                // Passage text is a UTF-8 sub-span of the verbatim text.
                // Dense-composition text is whole-document; sub-span
                // splitting on it is not supported — passages embed the
                // verbatim sub-span only (denseText: nil → falls back to text).
                return IndexUnit(key: key,
                                 text: String(decoding: bytes, as: UTF8.self),
                                 denseText: nil)
            }
            // Replace the durable passage-range rows for this content.
            _ = try await storage.rowStore.delete(
                table: "corpus_passages",
                where: .eq(Column(table: "corpus_passages", name: "content_id"),
                           .text(record.id)))
            for (unit, range) in zip(units, ranges) {
                _ = try await storage.rowStore.insert(table: "corpus_passages", values: [
                    "passage_id": .text(unit.key),
                    "content_id": .text(record.id),
                    "revision": .int(record.revision),
                    "digest": .text(record.digest),
                    "utf8_start": .int(Int64(range.utf8Start)),
                    "utf8_length": .int(Int64(range.utf8Length)),
                    "policy_fingerprint": .text(configuration.indexUnit.persistedFingerprint)
                ])
            }
#endif
        }

        // Anything previously derived that is NOT a fresh unit is stale.
        let freshKeys = Set(units.map(\.key))
        staleKeys.subtract(freshKeys)
        if !staleKeys.isEmpty {
            let shared = try await sharedRepresentationFamilies()
            try await deleteDerivedRows(unitKeys: staleKeys, shared: shared)
        }
        return units
    }

    /// Every derived-row key currently attributable to `id`: the
    /// whole-content key plus any recorded passage keys.
    func unitKeys(for id: CorpusContentID) async throws -> Set<String> {
        var keys: Set<String> = [id]
#if CORPUSKIT_STANDALONE_PASSAGES
        if case .tokenWindows = configuration.indexUnit {
            let rows = try await storage.rowStore.query(
                table: "corpus_passages",
                where: .eq(Column(table: "corpus_passages", name: "content_id"), .text(id)),
                orderBy: [], limit: nil, offset: nil)
            for row in rows {
                if case let .text(passageID)? = row["passage_id"] { keys.insert(passageID) }
            }
        }
#endif
        return keys
    }
}
