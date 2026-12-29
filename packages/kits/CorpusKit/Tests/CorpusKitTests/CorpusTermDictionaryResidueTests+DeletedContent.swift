// CorpusTermDictionaryResidueTests: deleted content tests. The suite and its traits are declared in CorpusTermDictionaryResidueTests.swift.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitProviders

extension CorpusTermDictionaryResidueTests {
    /// V4 term dictionary carries no residue for deleted corpus content.
    ///
    /// Sequence: ingest A (nonce; the first train) → expunge A → ingest B → reindex.
    ///
    /// Three assertions made after expunge + reindex:
    ///   (1) corpus_provider_term_payload: no row for nonce term.
    ///   (2) corpus_provider_term_dictionary: no row with the RI bit set for
    ///       the nonce term. replaceTermPayloads now clears the bit and deletes
    ///       the row when no model claims the term.
    ///   (3) loadTermPayloads("random-indexing-v1"): nonce term absent.
    @Test("V4 term dictionary carries no residue for deleted corpus content")
    func dictionaryCarriesNoResidueForDeletedContent() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            let riProvider = RandomIndexingProvider()
            let corpus = try await Corpus(
                storage: storage,
                model: .randomIndexing(provider: riProvider))

            // Phase 1: ingest content A, which contributes the nonce and its neighbor.
            // RI accumulates co-occurrence vectors in-memory; persistMaintainedCounts
            // calls persistCounts → replaceTermPayloads, writing the nonce term into
            // corpus_provider_term_dictionary and corpus_provider_term_payload.
            try await corpus.ingest(Self.textA, sourceID: "source-A", now: Self.t1)

            // Pre-expunge baseline: nonce term must appear in the dictionary.
            // If it does not, the provider did not use the v4 path and the test
            // is non-discriminating (all three assertions would trivially pass).
            let dictBeforeExpunge = try await Self.termDictRows(Self.nonceToken, storage: storage)
            guard !dictBeforeExpunge.isEmpty else {
                Issue.record(
                    """
                    Pre-expunge baseline failed: '\(Self.nonceToken)' not found in \
                    corpus_provider_term_dictionary after ingest (the first train). \
                    RI must produce a non-zero vocab entry for the nonce token. \
                    Check that the tokenizer preserves the token as a single unit \
                    and that RandomIndexingProvider.decomposeCounts() returned non-nil.
                    """)
                return
            }

            // Phase 2: expunge content A. Clears invertedIndex, vectorStore,
            // removedSourceStore. Does NOT directly touch corpus_provider_term_dictionary
            // or corpus_provider_term_payload — those are repaired on the next reindex.
            try await corpus.expunge(sourceID: "source-A", now: Self.t2)

            // Phase 3: ingest content B (no nonce term).
            try await corpus.ingest(Self.textB, sourceID: "source-B", now: Self.t2)

            // Phase 4: reindex. A standalone RI slot always retrains on the corpus
            // path (its live fold order is not provably the canonical one), so
            // replaceTermPayloads is called with B's term set only.
            //
            // After writing B's terms, replaceTermPayloads clears
            // the RI bit on the nonce term's dictionary row (it is absent from B's
            // set), then deletes the row because no other model claimed it.
            try await corpus.reindex(now: Self.t2)

            // Fetch the nonce term's current dictionary and payload rows.
            let dictRows = try await Self.termDictRows(Self.nonceToken, storage: storage)
            let payloadRows = try await Self.termPayloadRows(dictRows: dictRows, storage: storage)

            // MARK: Assertion (1) — no payload row
            //
            // replaceTermPayloads blanket-deletes all payload rows for the model,
            // then re-inserts only the surviving terms. The nonce is absent from
            // B's term set, so its payload row is not re-inserted.
            #expect(payloadRows.isEmpty,
                    """
                    corpus_provider_term_payload must have no row for '\(Self.nonceToken)' \
                    (RI model_id=\(Self.riModelInt)) after expunge + reindex. \
                    Found \(payloadRows.count) row(s). replaceTermPayloads should have \
                    deleted the payload during the corpus-path write.
                    """)

            // MARK: Assertion (2) — no dictionary row at all for the nonce term
            //
            // replaceTermPayloads clears the model's bit for terms absent from the
            // incoming set and deletes the row when the bitmask reaches zero.
            // The nonce term is not in B's set and no other model claimed it,
            // so the row must be gone entirely.
            //
            // The row itself is what this asserts, not just the bitmask. The term
            // TEXT is the deleted content's token: a row left behind carrying
            // models=0 would still hold that text in the estate, which is the
            // residue this guarantee forbids. Clearing the bit alone does not
            // satisfy it.
            #expect(dictRows.isEmpty,
                    """
                    corpus_provider_term_dictionary must have NO row for '\(Self.nonceToken)' \
                    after expunge + reindex — the term text belongs to deleted content. \
                    Found \(dictRows.count) row(s): \(dictRows). A row surviving with a \
                    zeroed bitmask is still residue.
                    """)

            // And, specifically, no row still claimed by the RI model.
            let nonceDictWithBit: [StorageRow] = dictRows.filter {
                guard case let .int(models) = $0["models"] ?? .null else { return false }
                return models & Self.riModelBit != 0
            }
            #expect(nonceDictWithBit.isEmpty,
                    """
                    corpus_provider_term_dictionary must have no row with the RI bit \
                    (\(Self.riModelBit)) set for '\(Self.nonceToken)' after expunge + reindex. \
                    Found \(nonceDictWithBit.count) row(s) with models bitmask including \
                    bit \(Self.riModelBit). The cleanup in replaceTermPayloads must remove \
                    the row when no model claims the term.
                    """)

            // MARK: Assertion (3) — loadTermPayloads returns no nonce term
            //
            // loadTermPayloads inner-joins corpus_provider_term_payload against
            // corpus_provider_term_dictionary filtered by the model bit. Both the
            // payload row and the dictionary row are gone, so the nonce term does
            // not appear in the loaded result.
            let countsStore = CorpusProviderCountsStore(storage: storage)
            let loadedTerms = try await countsStore.loadTermPayloads(modelID: "random-indexing-v1")
            let noncePresent = loadedTerms.map(\.term).contains(Self.nonceToken)
            #expect(!noncePresent,
                    """
                    loadTermPayloads('random-indexing-v1') must not return '\(Self.nonceToken)' \
                    after expunge + reindex. Both the payload row and the dictionary row \
                    are deleted, so the join returns nothing for this term. \
                    Found the nonce among \(loadedTerms.count) loaded terms.
                    """)
        }
    }
}
