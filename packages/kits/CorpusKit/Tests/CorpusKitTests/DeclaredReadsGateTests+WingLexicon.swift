// DeclaredReadsGateTests: wing lexicon tests. The suite and its traits are declared in DeclaredReadsGateTests.swift.

import CorpusKitTestSupport
import Foundation
import Testing
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import Synchronization

extension DeclaredReadsGateTests {
    // MARK: C5
    /// C5 gate (a). Over an estate whose payload table was enrolled and filled by a
    /// rebuild, a new WingLexiconStore on a FRESH instance (counts and basis declared on
    /// it, the payload declaration not) returns the same neighbours. Proves the store
    /// opens its own payload declaration before it reads the payload.
    @Test func wingLexiconStoreOpensItsPayloadDeclarationOnAFreshInstance() async throws {
        let url = Self.scratchURL("declared-reads-wing")
        let expected = try await enrolledEstate(url)
        #expect(expected.neighbours.contains(where: { $0.termID == "apple" }))

        let fresh = DeclaringOnlyStorage(inner: try Self.sqliteInstance(url))
        try await fresh.openExisting(schema: CorpusProviderCountsStore.schemaDeclaration)
        try await fresh.openExisting(schema: BasisStore.schemaDeclaration)
        let read = try await WingLexiconStore(storage: fresh).neighbours(wingID: wingID, term: "anchor")
        #expect(read == expected)
        await fresh.close()
    }

    /// C5 gate (b). A store over an instance whose estate has a current wing checkpoint
    /// but no payload table reports `WingLexiconError.unavailable`, not a raw storage error.
    /// The checkpoint row is copied from an enrolled estate so `neighbours` gets past its
    /// generation check and reaches the payload.
    @Test func wingLexiconStoreWithoutPayloadTableReportsUnavailable() async throws {
        let enrolled = Self.scratchURL("declared-reads-wing-source")
        _ = try await enrolledEstate(enrolled)
        let modelID = try WingLexiconStore.modelID(wingID: wingID)
        let sourceStorage = try Self.sqliteInstance(enrolled)
        try await sourceStorage.openExisting(schema: CorpusProviderCountsStore.schemaDeclaration)
        let checkpoint = try #require(try await CorpusProviderCountsStore(storage: sourceStorage)
            .load(modelID: modelID, modelVersion: "wing-lexicon-current-v1"))
        await sourceStorage.close()

        let bare = try Self.sqliteInstance(Self.scratchURL("declared-reads-wing-bare"))
        try await bare.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await bare.migrate(to: BasisStore.schemaDeclaration)
        try await CorpusProviderCountsStore(storage: bare).upsert(checkpoint)
        #expect(try await bare.tableExists("corpus_wing_lexicon_payload") == false)

        do {
            _ = try await WingLexiconStore(storage: bare).neighbours(wingID: wingID, term: "anchor")
            Issue.record("neighbours returned normally over an estate with no payload table")
        } catch let error as WingLexiconError {
            #expect(error == .unavailable)
        } catch {
            Issue.record("neighbours threw \(type(of: error)): \(error); expected WingLexiconError.unavailable")
        }
        await bare.close()
    }
}
