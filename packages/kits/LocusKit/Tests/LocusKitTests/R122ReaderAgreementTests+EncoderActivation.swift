import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Encoder activation clears bit 14 on cluster-A facts only, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Encoder activation clears bit 14 on cluster-A facts only

    @Test("state raw r: activating an encoder clears a fact's bit 14 iff r is 0-3",
          arguments: R122ReaderAgreementTests.liveRaws)
    func activationClearsTheFactBitOnlyWhenLive(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(encoderRow("r122-encoder-a"))
        try await registry.upsert(encoderRow("r122-encoder-b"))
        try await registry.activate(modelID: "r122-encoder-a")
        let id = "r122-l4-fact-\(raw)"
        try await fileFact(store, storage: storage, id: id, raw: raw, indexed: true)

        try await registry.activate(modelID: "r122-encoder-b")
        let after = try #require(try await store.getKGFact(id: id))
        let expectedIndexed = !Self.isCurrentlyBelieved(raw)
        #expect(after.isFactVectorsIndexed == expectedIndexed,
                "state raw \(raw): bit 14 after activation is \(after.isFactVectorsIndexed), expected \(expectedIndexed)")
    }
}
