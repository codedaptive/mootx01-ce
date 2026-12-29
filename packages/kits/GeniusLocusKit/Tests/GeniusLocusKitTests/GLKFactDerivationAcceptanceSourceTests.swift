import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite struct GLKFactDerivationAcceptanceSourceTests {
    enum FormatCase: CaseIterable {
        case absent, old, threshold, later, missing, unregistered, malformed
    }

    @Test(arguments: FormatCase.allCases)
    func carriesBindingProtocolByEstateFormat(_ fixture: FormatCase) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let declaration = EstateFormatStore.schemaDeclaration
        if fixture != .absent {
            let schema = fixture == .unregistered
                ? SchemaDeclaration(kitID: "CompositeFixture", version: 1, tables: declaration.tables)
                : declaration
            try await storage.open(schema: schema)
        }
        if fixture != .absent && fixture != .missing {
            let major: Int64 = fixture == .later ? 2 : 1
            let minor: Int64 = fixture == .old ? 10 : (fixture == .later ? 0 : 11)
            _ = try await storage.rowStore.insert(table: "glk_estate_format", values: [
                "id": .text("estate-format"), "major": .int(major),
                "minor": fixture == .malformed ? .text("bad") : .int(minor),
                "updated_at": .timestamp(Date(timeIntervalSince1970: 0))
            ])
        }
        #expect(try await storage.currentSchemaVersion(for: "LocusKitFactDerivations") == 0)
        #expect(try await storage.tableExists("fact_derivation_bindings") == false)
        if fixture == .unregistered {
            #expect(try await storage.currentSchemaVersion(for: "GLKEstateFormat") == 0)
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_11)
        }
        let source = GLKFactDerivationAcceptanceSource(storage: storage)
        if fixture == .missing || fixture == .malformed {
            let error = StorageError.invalidQuery(detail: "registered estate format is missing or malformed")
            await #expect(throws: error) { try await source.carriesBindingProtocolByEstateFormat() }
            await #expect(throws: error) { try await FactDerivationBindingStore.hasProtocolSchema(storage: storage, acceptanceSource: source) }
            await #expect(throws: error) { try await FactDerivationBindingStore.hasProtocolSchema(storage: storage) }
        } else {
            let expected = fixture == .threshold || fixture == .later
            #expect(try await source.carriesBindingProtocolByEstateFormat() == expected)
            #expect(try await FactDerivationBindingStore.hasProtocolSchema(storage: storage, acceptanceSource: source) == expected)
            #expect(try await FactDerivationBindingStore.hasProtocolSchema(storage: storage) == expected)
        }
    }

    enum PointerCase: CaseIterable { case current, absent, dangling, selectOther, unrelated }

    @Test(arguments: PointerCase.allCases)
    func acceptancePointer(_ fixture: PointerCase) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        let revision = SourceRevision(estateID: "11111111-1111-4111-8111-111111111111",
            sourceID: "22222222-2222-4222-8222-222222222222",
            contentDigest: "6f6ff2ad1a891c43ce2aa09c34743e52f5f86e182b045c82b4c92a9b381d2092",
            contextRevision: "attribution-v1")
        let work = WorkKey(sourceRevision: revision, taskID: "fact-extraction", semanticRecipeID: "grounded-facts-v1",
                           catalogID: "fact-shapes-v1", targetPolicyRevision: "default-v1")
        let workDigest = "489f3f8df154cee0e9abb1b05a70a0d46d5e7c94f7adfa41065c14f168d3d3d4"
        let sourceDigest = "ca2724a5ff8687f34f08547cc8ed82bee2acf95844c6cecc33215ce4eca20707"
        let resultID = "1f7ca61e-38f4-5676-99e7-156148c12445"
        let store = DerivationStore(storage: storage)
        if fixture == .current {
            let ranges = [SourceByteRange(start: 0, end: 45)]
            let result = try DerivationResult(workKey: work, producerDeviceID: "44444444-4444-4444-8444-444444444444",
                packageID: "nuextract1.5-tiny-q8", providerRecipeID: "nuextract-template-v1", qualityProfileID: "small-qualified",
                outcome: .completeWithResults, coverage: .init(requestedShapeIDs: ["birthday", "employment"],
                    coveredRangesByShape: ["birthday": ranges, "employment": ranges], complete: true),
                artifactRefs: [.init(artifactID: "33333333-3333-4333-8333-333333333333", kind: "fixture.payload.v1",
                    digest: "ac2215cbbe17dd654abce736fc38a70cf47858db4d0ecce4fb3f8f5bf2661f83", byteCount: 47)],
                createdAt: 1700000000123)
            try await store.stage(result)
        }
        if fixture != .absent {
            let id = try DerivationIdentity.resultID(digest: DerivationIdentity.digest(
                namespace: "moot.derivation-acceptance.v1", canonicalData: Data(workDigest.utf8)))
            _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: [
                "id": .text(id), "work_key_digest": .text(workDigest), "result_id": .text(resultID),
                "result_digest": .text("9a83ec33cee48b22488f1281df7fb4aa32d71a2a0c28098416b8459347adc32a"),
                "source_revision_digest": .text(sourceDigest), "quality_rank": .int(1), "outcome": .text("complete_with_results")
            ])
        }
        if fixture == .selectOther || fixture == .unrelated {
            _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: [
                "id": .text("other-pointer"), "work_key_digest": .text("other-work-digest"),
                "result_id": .text("other-result"), "result_digest": .text("other-result-digest"),
                "source_revision_digest": .text("other-source-digest"), "quality_rank": .int(2),
                "outcome": .text("complete_with_results")
            ])
        }
        let source = GLKFactDerivationAcceptanceSource(storage: storage)
        let digest: String
        let expected: FactDerivationAcceptancePointer?
        switch fixture {
        case .selectOther:
            digest = "other-work-digest"
            expected = .init(resultID: "other-result", sourceRevisionDigest: "other-source-digest")
        case .unrelated:
            digest = "unrelated-work-digest"
            expected = nil
        case .absent:
            digest = workDigest
            expected = nil
        case .current, .dangling:
            digest = workDigest
            expected = .init(resultID: "1f7ca61e-38f4-5676-99e7-156148c12445",
                sourceRevisionDigest: "ca2724a5ff8687f34f08547cc8ed82bee2acf95844c6cecc33215ce4eca20707")
        }
        #expect(try await source.acceptancePointer(workKeyDigest: digest) == expected)
        if fixture == .dangling {
            #expect(try await store.acceptedWithQualityRank(workKey: work)?.result.resultID == nil)
            #expect(expected != nil)
        }
        if fixture == .current {
            #expect(try await store.acceptedWithQualityRank(workKey: work)?.result.resultID == "1f7ca61e-38f4-5676-99e7-156148c12445")
        }
    }
}
