// ReceivedDuplicateKeyCrossPortTests+ReceiverChecks.swift
// ReceivedDuplicateKeyCrossPortTests: the receiver's artifact check and DerivationStore.result refusal (suite declared in ReceivedDuplicateKeyCrossPortTests.swift).

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension ReceivedDuplicateKeyCrossPortTests {
    /// The receiver's artifact check (`validateReceivedArtifact`, which
    /// `prepare` runs) refuses every refused `facts-v1` case and passes every
    /// accepted one, for a result whose artifact reference names those bytes.
    @Test("the receiver's artifact check refuses a duplicated key and passes the controls")
    func theReceiverArtifactCheckRefusesADuplicatedKey() throws {
        let f = try Fixture.load()
        let text = "Ada lives in Paris."
        func valid(_ artifact: Data) throws -> Bool {
            let result = try Self.result(text: text, artifact: artifact)
            return GeniusLocusKit.validateReceivedArtifact(result, artifacts: ["facts-v1": artifact],
                source: DerivationSourceSnapshot(revision: result.workKey.sourceRevision, text: text), lattice: nil)
        }
        #expect(try valid(Data(f.baseArtifact.utf8)))
        let refused = f.refused.filter { $0.artifactID == "facts-v1" }
        #expect(refused.count == 26)
        for c in refused { #expect(try !valid(Data(c.text.utf8)), "\(c.name)") }
        let accepted = f.accepted.filter { $0.artifactID == "facts-v1" }
        #expect(accepted.count == 10)
        for c in accepted { #expect(try valid(Data(c.text.utf8)), "\(c.name)") }
    }

    /// A repeated key inside `coverage.coveredRangesByShape`, a dictionary,
    /// which `JSONDecoder` reads as its first value and serde_json as its last.
    /// A forged range written last leaves the real one first, so the bare
    /// decode reads the staged result and its identity holds: only the
    /// duplicate check refuses it. Written first, the forged range is what a
    /// bare decode reads.
    @Test("a received envelope with a duplicated key is refused at DerivationStore.result")
    func aDuplicatedEnvelopeKeyIsRefused() async throws {
        let result = try Self.result(text: "Ada lives in Paris.", artifact: nil)
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "duplicate-key-receiver")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: Date(timeIntervalSince1970: 1_800_000_000))
        let store = DerivationStore(storage: storage)
        try await store.stage(result)
        #expect(try await store.result(id: result.resultID) == result)
        let text = String(decoding: try DerivationIdentity.canonicalData(result), as: UTF8.self)
        let shape = FactDerivationAdapter.shapeID
        let open = "\"coveredRangesByShape\":{\"\(shape)\":"
        let at = try #require(text.range(of: open)).upperBound
        let realEnd = try #require(text[at...].firstIndex(of: "]"))
        let real = String(text[at...realEnd])
        let forged = "[{\"end\":1,\"start\":0}]"
        #expect(real != forged)
        let forgedLast = String(text[..<at]) + real + ",\"\(shape)\":" + forged + String(text[text.index(after: realEnd)...])
        let forgedFirst = String(text[..<at]) + forged + ",\"\(shape)\":" + String(text[at...])
        // Without the check, Foundation reads the forged-last envelope as the
        // staged result (identity intact) and the forged-first one as another.
        let bare = try JSONDecoder().decode(DerivationResult.self, from: Data(forgedLast.utf8))
        #expect(bare == result)
        #expect(try bare.validatesIdentity())
        #expect(try JSONDecoder().decode(DerivationResult.self, from: Data(forgedFirst.utf8)) != result)
        for envelope in [forgedLast, forgedFirst] {
            _ = try await storage.rowStore.update(table: "derivation_results",
                values: ["envelope": .blob(Data(envelope.utf8))],
                where: .eq(Column(table: "derivation_results", name: "id"), .text(result.resultID)))
            await #expect(throws: DecodingError.self) { try await store.result(id: result.resultID) }
        }
    }
}
