// CorpusContentBoundaryTests.swift
//
// Content-boundary, schema-profile, and checkpoint coverage.
//
// The conformance harness exercises the source/store contract against the
// standalone `CorpusDocumentStore` on SQLite.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Suites

@Suite("CorpusContentBoundary", .serialized, .scratchDirectory)
struct CorpusContentBoundaryTests {

    // MARK: Document-store conformance

    @Test func documentStoreSatisfiesTheContentStoreContract() async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusDocumentStore.schemaDeclaration)
        try await exerciseContentStoreConformance(CorpusDocumentStore(storage: storage))
    }

    @Test func documentStoreSurvivesReopen() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("corpuskit-docstore-\(UUID().uuidString).sqlite3")
        defer { try? FileManager.default.removeItem(at: url) }
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))

        let first = try SQLiteStorage(configuration: config)
        try await first.migrate(to: CorpusDocumentStore.schemaDeclaration)
        let store1 = CorpusDocumentStore(storage: first)
        _ = try await store1.put("Persisted across reopen.", id: "doc-r", now: Self.harnessNow)

        // A NEW store over a NEW storage on the same file continues the
        // journal without gaps or seq reuse.
        let second = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await second.migrate(to: CorpusDocumentStore.schemaDeclaration)
        let store2 = CorpusDocumentStore(storage: second)
        let record = try await store2.record(for: "doc-r")
        #expect(record?.revision == 1)
        _ = try await store2.put("Persisted across reopen, revised.", id: "doc-r", now: Self.harnessNow)
        let feed = try await store2.changes(since: nil, limit: 10)
        #expect(feed.changes.map(\.revision) == [1, 2])
    }

    @Test func digestIsCrossPortStable() {
        // Frozen SHA-256 vectors, shared with the Rust port.
        #expect(CorpusContentDigest.digest("")
            == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        #expect(CorpusContentDigest.digest("hello")
            == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
    }

    /// CORPUSKIT_SPEC I-7; twin: scoped_centroids_tests.rs content_digest_bytes_matches_string_and_long_sha256_vector.
    @Test func digestByteOverloadsMatchStringForEmptyAndLongInputs() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        for (text, expected) in [("", empty), ("abc", abc)] {
            #expect(CorpusContentDigest.digest(text) == expected)
            #expect(CorpusContentDigest.digest(Array(text.utf8)) == expected)
            #expect(CorpusContentDigest.digest(Data(text.utf8)) == expected)
        }
        let long = String(repeating: "a", count: 10_000)
        let expected = CorpusContentDigest.digest(long)
        #expect(CorpusContentDigest.digest(long) == expected)
        #expect(CorpusContentDigest.digest(Array(long.utf8)) == expected)
        #expect(CorpusContentDigest.digest(Data(long.utf8)) == expected)
    }

    // MARK: Operating-mode / index-unit validation

#if CORPUSKIT_STANDALONE_PASSAGES
    @Test func attachedModeRejectsPassageConfigurationBeforeWriting() {
        #expect(throws: CorpusKitError.self) {
            _ = try CorpusContentConfiguration(
                mode: .attached,
                indexUnit: .tokenWindows(windowTokens: 512, overlapTokens: 64))
        }
    }

    @Test func invalidPassageWindowsAreRejected() {
        #expect(throws: CorpusKitError.self) {
            _ = try CorpusContentConfiguration(
                mode: .standalone,
                indexUnit: .tokenWindows(windowTokens: 0, overlapTokens: 0))
        }
        #expect(throws: CorpusKitError.self) {
            _ = try CorpusContentConfiguration(
                mode: .standalone,
                indexUnit: .tokenWindows(windowTokens: 512, overlapTokens: 512))
        }
    }
#endif

    @Test func validConfigurationsConstructAndGateMutation() throws {
        let attached = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        #expect(!attached.allowsContentMutation)
        let standaloneWhole = try CorpusContentConfiguration(
            mode: .standalone, indexUnit: .wholeContent)
        #expect(standaloneWhole.allowsContentMutation)
#if CORPUSKIT_STANDALONE_PASSAGES
        let standalonePassages = try CorpusContentConfiguration(
            mode: .standalone,
            indexUnit: .tokenWindows(windowTokens: 512, overlapTokens: 64))
        #expect(standalonePassages.allowsContentMutation)
#endif
    }

}
