import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
import SubstrateTypes

/// A fact result's `filedAt` travels in reference-date seconds in both ports
/// (GENIUSLOCUSKIT_INTERFACE, Fact-result artifacts). The shared
/// fixture `Tests/Fixtures/adr032033/P14-fact-artifact-filed-at.json` holds one
/// fact at two filing instants (sub-second, and `wholeSecond`, which the ports
/// print differently) and the exact `facts-v1` bytes each port writes for each.
/// Rust twin:
/// `derivation_receiver::fact_artifact_filed_at_tests` and
/// `fact_adapter::fact_artifact_filed_at_tests`.
@Suite("Fact artifact filedAt, cross-port", .serialized)
struct FactArtifactFiledAtCrossPortTests {
    private struct Fixture: Decodable {
        struct Fact: Decodable {
            let id, subject, predicate, object, sourceDrawerID, addedBy, foreignSourceKey, foreignRecordID: String
            let evidenceQuote, sourceDigest, extractorProviderID, extractorModelID, extractorModelVersion: String
            let extractionSchemaVersion, searchProjection, searchProjectionVersion: String
            let evidenceStart, evidenceEnd, evidenceStartUTF8Byte, evidenceEndUTF8Byte: Int
            let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
        }
        let sourceText: String
        let filedAtMillis: Int64
        let wireFiledAt: Double
        let fact: Fact
        let swiftArtifact: String
        let rustArtifact: String
        /// The same fact filed at a whole second, which the two ports print
        /// differently (Swift `821692800`, serde_json `821692800.0`).
        struct Case: Decodable { let filedAtMillis: Int64; let wireFiledAt: Double; let swiftArtifact, rustArtifact: String }
        let wholeSecond: Case

        /// Both filing instants: the sub-second top-level case, then `wholeSecond`.
        var cases: [Case] {
            [Case(filedAtMillis: filedAtMillis, wireFiledAt: wireFiledAt, swiftArtifact: swiftArtifact,
                  rustArtifact: rustArtifact), wholeSecond]
        }

        static func load() throws -> Self {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
                .appendingPathComponent("Fixtures/adr032033/P14-fact-artifact-filed-at.json")
            return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        }

        /// The fixture fact as the fact duty stages it: `filedAt` built from
        /// whole milliseconds (`FactExtractionWorkflow`).
        func staged(_ millis: Int64) -> KGFact {
            KGFact(id: fact.id, subject: fact.subject, predicate: fact.predicate, object: fact.object,
                sourceDrawerID: fact.sourceDrawerID, addedBy: fact.addedBy, foreignSourceKey: fact.foreignSourceKey,
                foreignRecordID: fact.foreignRecordID, evidenceQuote: fact.evidenceQuote,
                evidenceStart: fact.evidenceStart, evidenceEnd: fact.evidenceEnd,
                evidenceStartUTF8Byte: fact.evidenceStartUTF8Byte, evidenceEndUTF8Byte: fact.evidenceEndUTF8Byte,
                sourceDigest: fact.sourceDigest, extractorProviderID: fact.extractorProviderID,
                extractorModelID: fact.extractorModelID, extractorModelVersion: fact.extractorModelVersion,
                extractionSchemaVersion: fact.extractionSchemaVersion, searchProjection: fact.searchProjection,
                searchProjectionVersion: fact.searchProjectionVersion, adjectiveBitmap: fact.adjectiveBitmap,
                operationalBitmap: fact.operationalBitmap, provenanceBitmap: fact.provenanceBitmap,
                filedAt: Date(timeIntervalSince1970: Double(millis) / 1000))
        }
    }

    @Test("Swift writes the shared wire form and decodes its own artifact's filedAt to the staged value")
    func swiftDecodesItsOwnFiledAt() throws {
        let f = try Fixture.load()
        for c in f.cases {
            let staged = f.staged(c.filedAtMillis)
            let bytes = try FactDerivationAdapter.factArtifactData([staged])
            #expect(String(decoding: bytes, as: UTF8.self) == c.swiftArtifact)
            let decoded = try #require(try GeniusLocusKit.receivedFacts(["facts-v1": bytes]).facts.first)
            #expect(decoded.filedAt == staged.filedAt)
            #expect(EpochMillis.from(decoded.filedAt) == c.filedAtMillis)
            #expect(decoded.filedAt.timeIntervalSinceReferenceDate == c.wireFiledAt)
            // The typed artifact carries the same date form.
            let typed = try FactDerivationAdapter.factArtifactData(TypedFactArtifact(facts: [staged], canonicalValues: [:]))
            let typedFact = try #require(try JSONDecoder().decode(TypedFactArtifact.self, from: typed).facts.first)
            #expect(typedFact.filedAt == staged.filedAt)
        }
    }

    /// An estate holding the fixture fact's row and binding for `result`, the
    /// row filed at `filedAtMillis`.
    private func receiver(_ f: Fixture, result: DerivationResult, filedAtMillis: Int64) async throws -> InMemoryStorage {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "filed-at-receiver")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        let fact = f.fact
        _ = try await storage.rowStore.upsert(table: "kg_facts", values: [
            "id": .text(fact.id), "subject": .text(fact.subject), "predicate": .text(fact.predicate),
            "object": .text(fact.object), "sourceDrawerID": .text(fact.sourceDrawerID), "addedBy": .text(fact.addedBy),
            "foreignSourceKey": .text(fact.foreignSourceKey), "foreignRecordID": .text(fact.foreignRecordID),
            "evidenceQuote": .text(fact.evidenceQuote), "evidenceStart": .int(Int64(fact.evidenceStart)),
            "evidenceEnd": .int(Int64(fact.evidenceEnd)), "evidenceStartUTF8Byte": .int(Int64(fact.evidenceStartUTF8Byte)),
            "evidenceEndUTF8Byte": .int(Int64(fact.evidenceEndUTF8Byte)), "sourceDigest": .text(fact.sourceDigest),
            "extractorProviderID": .text(fact.extractorProviderID), "extractorModelID": .text(fact.extractorModelID),
            "extractorModelVersion": .text(fact.extractorModelVersion),
            "extractionSchemaVersion": .text(fact.extractionSchemaVersion),
            "searchProjection": .text(fact.searchProjection), "searchProjectionVersion": .text(fact.searchProjectionVersion),
            "adjectiveBitmap": .int(fact.adjectiveBitmap), "operationalBitmap": .int(fact.operationalBitmap),
            "provenanceBitmap": .int(fact.provenanceBitmap), "template_bitmap": .int(0),
            "derivation_result_id": .text(result.resultID),
            "filedAt": .timestamp(Date(timeIntervalSince1970: Double(filedAtMillis) / 1000))
        ], conflictColumns: ["id"])
        _ = try await storage.rowStore.upsert(table: "fact_derivation_bindings", values: [
            "id": .text(fact.id), "result_id": .text(result.resultID),
            "work_key_digest": .text(try result.workKey.digest()),
            "source_revision_digest": .text(try result.workKey.sourceRevision.digest()), "content_kind": .int(0)
        ], conflictColumns: ["id"])
        return storage
    }

    private func result(_ f: Fixture, artifact: Data) throws -> DerivationResult {
        let revision = SourceRevision(estateID: "estate", sourceID: f.fact.sourceDrawerID,
            contentDigest: DerivationIdentity.contentDigest(f.sourceText), contextRevision: "content-kind:0")
        return try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: FactDerivationAdapter.taskID,
                semanticRecipeID: FactDerivationAdapter.semanticRecipeID, catalogID: FactDerivationAdapter.catalogID,
                targetPolicyRevision: FactDerivationAdapter.targetPolicyRevision),
            producerDeviceID: "peer", packageID: "\(f.fact.extractorModelID)@\(f.fact.extractorModelVersion)",
            providerRecipeID: "recipe", qualityProfileID: "profile", outcome: .completeWithResults,
            coverage: DerivationCoverage(requestedShapeIDs: [FactDerivationAdapter.shapeID],
                coveredRangesByShape: [FactDerivationAdapter.shapeID: [.init(start: 0, end: f.sourceText.utf8.count)]],
                complete: true),
            artifactRefs: [DerivationArtifactRef(artifactID: "facts-v1", kind: "kg-facts.v1",
                digest: DerivationIdentity.rawDigest(artifact), byteCount: artifact.count)],
            createdAt: 0)
    }

    @Test("a Rust-produced and a Swift-produced fact result are accepted by the Swift receiver, filedAt equal to the millisecond")
    func swiftReceiverAcceptsBothPortsArtifacts() async throws {
        let f = try Fixture.load()
        #expect(f.fact.sourceDigest == DerivationIdentity.contentDigest(f.sourceText))
        for c in f.cases {
            for artifact in [Data(c.rustArtifact.utf8), Data(c.swiftArtifact.utf8)] {
                let result = try result(f, artifact: artifact)
                let artifacts = ["facts-v1": artifact]
                let decoded = try #require(try GeniusLocusKit.receivedFacts(artifacts).facts.first)
                #expect(EpochMillis.from(decoded.filedAt) == c.filedAtMillis)
                #expect(GeniusLocusKit.validEvidence(decoded, source: DerivationSourceSnapshot(
                    revision: result.workKey.sourceRevision, text: f.sourceText), result: result))
                let storage = try await receiver(f, result: result, filedAtMillis: c.filedAtMillis)
                #expect(try await GeniusLocusKit.validateReceivedFactRows(result, artifacts: artifacts, rowStore: storage.rowStore))
            }
        }
    }

    @Test("a fact whose filedAt is missing or not a number does not decode, in either artifact kind, as Rust refuses it at preparation")
    func aFactWithoutANumericFiledAtDoesNotDecode() throws {
        let f = try Fixture.load()
        let field = "\"filedAt\":\(f.wireFiledAt),"
        #expect(f.swiftArtifact.contains(field))
        for hostile in ["", "\"filedAt\":\"1\",", "\"filedAt\":null,"] {
            let facts = f.swiftArtifact.replacingOccurrences(of: field, with: hostile)
            #expect(throws: (any Error).self) { try GeniusLocusKit.receivedFacts(["facts-v1": Data(facts.utf8)]) }
            let typed = "{\"canonicalValues\":{},\"facts\":\(facts)}"
            #expect(throws: (any Error).self) { try GeniusLocusKit.receivedFacts(["canonical-facts-v1": Data(typed.utf8)]) }
        }
        // The same typed payload with the fact's filedAt intact decodes.
        let intact = "{\"canonicalValues\":{},\"facts\":\(f.swiftArtifact)}"
        #expect(try GeniusLocusKit.receivedFacts(["canonical-facts-v1": Data(intact.utf8)]).facts.count == 1)
    }

    @Test("the Swift receiver refuses an artifact whose filedAt differs from the stored row's")
    func swiftReceiverRefusesAMismatchedFiledAt() async throws {
        let f = try Fixture.load()
        let artifact = Data(f.rustArtifact.utf8)
        let result = try result(f, artifact: artifact)
        let artifacts = ["facts-v1": artifact]
        // The row was filed one millisecond later than the artifact says.
        let later = try await receiver(f, result: result, filedAtMillis: f.filedAtMillis + 1)
        #expect(try await !GeniusLocusKit.validateReceivedFactRows(result, artifacts: artifacts, rowStore: later.rowStore))
        // The artifact carries another date than the row: refused.
        let shifted = Data(f.rustArtifact.replacingOccurrences(of: "\"filedAt\":\(f.wireFiledAt)",
            with: "\"filedAt\":\(f.wireFiledAt + 1)").utf8)
        #expect(shifted != artifact)
        let shiftedResult = try self.result(f, artifact: shifted)
        let stored = try await receiver(f, result: shiftedResult, filedAtMillis: f.filedAtMillis)
        #expect(try await !GeniusLocusKit.validateReceivedFactRows(shiftedResult, artifacts: ["facts-v1": shifted],
            rowStore: stored.rowStore))
        // The milliseconds-since-1970 form (the pre-2S21c Swift artifact) is refused too.
        let legacy = try DerivationIdentity.canonicalData([f.staged(f.filedAtMillis)])
        let legacyResult = try self.result(f, artifact: legacy)
        let legacyStore = try await receiver(f, result: legacyResult, filedAtMillis: f.filedAtMillis)
        #expect(try await !GeniusLocusKit.validateReceivedFactRows(legacyResult, artifacts: ["facts-v1": legacy],
            rowStore: legacyStore.rowStore))
    }
}
