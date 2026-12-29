// CountsIntegrityRunnerFalsificationTests: payload and sentinel tests. The suite and its traits are declared in CountsIntegrityRunnerFalsificationTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

extension CountsIntegrityRunnerFalsificationTests {
    // MARK: - I-3 payload with no dictionary entry
    /// A payload row nothing can reach: no dictionary row maps a term string
    /// to this `term_id`, so the bytes are resident and unqueryable.
    @Test("I-3 fires on a payload row with no dictionary entry")
    func i3_payloadWithoutDictionaryEntryIsCaught() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(99),
                     "vector": .blob(Data(repeating: 2, count: 8))])

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i3-broken")
        await withKnownIssue("I-3 must reject a payload row the dictionary does not describe") {
            try await runner.termPayloadMatchesDictionary()
        }
    }

    /// The subtler I-3 case: the dictionary knows the term, but does not set
    /// THIS model's bit. The payload is still unreachable through it.
    @Test("I-3 fires when the dictionary omits this model's bit")
    func i3_dictionaryMissingModelBitIsCaught() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        // Dictionary claims model 1 only; payload is written for model 3.
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(7), "term": .text("mismatched"),
                     "models": .int(Int64(1) << 1)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(7),
                     "vector": .blob(Data(repeating: 4, count: 8))])

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i3-mismatch")
        await withKnownIssue("I-3 must reject a payload whose model bit is unset") {
            try await runner.termPayloadMatchesDictionary()
        }
    }

    @Test("I-3 stays silent when payload and dictionary agree")
    func i3_cleanPasses() async throws {
        let (storage, _) = try await openStore()
        defer { Task { await storage.close() } }

        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(7), "term": .text("agreed"),
                     "models": .int(Int64(1) << 3)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(7),
                     "vector": .blob(Data(repeating: 4, count: 8))])

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i3-clean")
        try await runner.termPayloadMatchesDictionary()
    }

    // MARK: - I-4 sentinel with surviving term rows
    /// The m2 case: a generation carrying the migration invalidation sentinel
    /// (empty counts blob) that still has v3 term rows. A restore would find
    /// those rows and use them, which is what the sentinel exists to prevent.
    @Test("I-4 fires on a sentinel blob that still has term rows")
    func i4_sentinelWithSurvivingTermRowsIsCaught() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [(term: "survivor", vector: Data(repeating: 7, count: 8))],
            into: storage.rowStore)
        try await seedCountsRow(store, storage.rowStore, counts: Data())

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i4-broken")
        await withKnownIssue("I-4 must reject term rows surviving an invalidation sentinel") {
            try await runner.invalidatedCountsHasNoSurvivingTermRows()
        }
    }

    /// Surviving v4 term rows alongside the sentinel are LEGAL — the migration
    /// leaves them deliberately. Widening I-4
    /// to the v4 tables would fail on a correctly migrated estate, so this pins
    /// the boundary rather than the behaviour.
    @Test("I-4 does not fire on surviving v4 term rows")
    func i4_doesNotFireOnSurvivingV4TermRows() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_dictionary",
            values: ["term_id": .int(1), "term": .text("kept"),
                     "models": .int(Int64(1) << 3)])
        _ = try await storage.rowStore.insert(
            table: "corpus_provider_term_payload",
            values: ["model_id": .int(3), "term_id": .int(1),
                     "vector": .blob(Data(repeating: 1, count: 8))])
        try await seedCountsRow(store, storage.rowStore, counts: Data())

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i4-v4")
        try await runner.invalidatedCountsHasNoSurvivingTermRows()
    }

    @Test("I-4 stays silent on a populated counts blob with term rows")
    func i4_cleanPasses() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }

        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [(term: "ordinary", vector: Data(repeating: 3, count: 8))],
            into: storage.rowStore)
        try await seedCountsRow(store, storage.rowStore, counts: Data([0x01, 0x02]))

        let runner = CountsIntegrityRunner(rowStore: storage.rowStore, label: "i4-clean")
        try await runner.invalidatedCountsHasNoSurvivingTermRows()
    }
}
