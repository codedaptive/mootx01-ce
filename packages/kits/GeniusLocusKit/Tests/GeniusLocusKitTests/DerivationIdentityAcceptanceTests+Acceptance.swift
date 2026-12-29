// DerivationIdentityAcceptanceTests+Acceptance.swift
// DerivationIdentityAcceptanceTests: durable acceptance and refusal to publish a stale or invalid result (suite and fixtures declared in DerivationIdentityAcceptanceTests.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit

extension DerivationIdentityAcceptanceTests {

    @Test("missing source and parts wait; validated duplicate acceptance is durable after reopening")
    func acceptancePersistsAndDuplicatesAreIdempotent() async throws {
        let (source, f) = try P03Fixture.load()
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("p03-acceptance-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: directory.appendingPathComponent("acceptance.sqlite")))
        let storage = try SQLiteStorage(configuration: config)
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        let store = DerivationStore(storage: storage)
        let envelope = try result(source, f)
        let snapshot = DerivationSourceSnapshot(revision: source.sourceRevision, text: source.sourceText)
        try await store.stage(envelope)
        #expect(try await store.result(id: envelope.resultID) == envelope)
        #expect(try await store.prepare(resultID: envelope.resultID, source: nil, policy: policy(source), validateArtifacts: fixtureValidator(f)).disposition == .waiting)
        #expect(try await store.prepare(resultID: envelope.resultID, source: snapshot, policy: policy(source), validateArtifacts: fixtureValidator(f)).disposition == .waiting)
        #expect(try await store.accepted(workKey: source.work) == nil)
        let part = DerivationResultPart(resultID: envelope.resultID, artifactID: f.artifact.artifactId,
            partIndex: 0, bytes: Data(f.artifact.text.utf8))
        #expect(part.digest == f.artifact.digest)
        try await store.stagePart(part)
        let ready = try await store.prepare(resultID: envelope.resultID, source: snapshot, policy: policy(source), validateArtifacts: fixtureValidator(f))
        #expect(ready.disposition == .ready)
        #expect(try await commit(ready, source: snapshot, storage: storage) == .accepted)
        try await store.stage(envelope)
        try await store.stagePart(part)
        let duplicate = try await store.prepare(resultID: envelope.resultID, source: snapshot, policy: policy(source), validateArtifacts: fixtureValidator(f))
        let repeated = try await commit(duplicate, source: snapshot, storage: storage)
        #expect(repeated == .accepted || repeated == .retained)
        #expect(try await store.accepted(workKey: source.work)?.resultID == envelope.resultID)
        await storage.close()
        let reopenedStorage = try SQLiteStorage(configuration: config)
        try await reopenedStorage.open(schema: DerivationStore.schemaDeclaration)
        let reopened = DerivationStore(storage: reopenedStorage)
        #expect(try await reopened.accepted(workKey: source.work) == envelope)
        #expect(try await reopened.result(id: envelope.resultID)?.outcome == .completeWithResults)
        await reopenedStorage.close()
    }

    @Test("corrupt artifact, changed source, deletion and revoked access cannot publish")
    func invalidOrStaleResultNeverPublishes() async throws {
        let (source, f) = try P03Fixture.load()
        let storage = try await backing(); let store = DerivationStore(storage: storage)
        let envelope = try result(source, f)
        try await store.stage(envelope)
        let corrupt = DerivationResultPart(resultID: envelope.resultID, artifactID: f.artifact.artifactId,
            partIndex: 0, bytes: Data("corrupt".utf8))
        try await store.stagePart(corrupt)
        let snapshot = DerivationSourceSnapshot(revision: source.sourceRevision, text: source.sourceText)
        #expect(try await store.prepare(resultID: envelope.resultID, source: snapshot, policy: policy(source), validateArtifacts: fixtureValidator(f)).disposition == .invalid)
        #expect(try await store.accepted(workKey: source.work) == nil)
        await #expect(throws: (any Error).self) {
            try await store.stagePart(.init(resultID: envelope.resultID, artifactID: f.artifact.artifactId,
                partIndex: 0, bytes: Data(f.artifact.text.utf8)))
        }
        let cleanStorage = try await backing(); let cleanStore = DerivationStore(storage: cleanStorage)
        try await cleanStore.stage(envelope)
        try await cleanStore.stagePart(.init(resultID: envelope.resultID, artifactID: f.artifact.artifactId,
            partIndex: 0, bytes: Data(f.artifact.text.utf8)))
        let changed = SourceRevision(estateID: source.sourceRevision.estateID, sourceID: source.sourceRevision.sourceID,
            contentDigest: DerivationIdentity.contentDigest("changed"), contextRevision: source.sourceRevision.contextRevision)
        let disallowed = [
            DerivationSourceSnapshot(revision: changed, text: "changed"),
            DerivationSourceSnapshot(revision: source.sourceRevision, text: source.sourceText, eligible: false),
            DerivationSourceSnapshot(revision: source.sourceRevision, text: source.sourceText, authorized: false),
            DerivationSourceSnapshot(revision: source.sourceRevision, text: "content digest does not match"),
        ]
        for current in disallowed {
            let refused = try await cleanStore.prepare(resultID: envelope.resultID, source: current, policy: policy(source), validateArtifacts: fixtureValidator(f))
            #expect(refused.disposition != .ready && refused.prepared == nil)
            #expect(try await cleanStore.accepted(workKey: source.work) == nil)
        }
        let prepared = try await cleanStore.prepare(resultID: envelope.resultID, source: snapshot, policy: policy(source), validateArtifacts: fixtureValidator(f))
        let staleCommit = try await commit(prepared, source: disallowed[0], storage: cleanStorage)
        #expect(staleCommit != .accepted)
        #expect(try await cleanStore.accepted(workKey: source.work) == nil,
                "source must be rechecked inside the final publication transaction")
    }
}
