import CorpusKitTestSupport
import Foundation
import PersistenceKit
import Testing

@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct CorpusErasureVectorReadTests {
    /// Expunge's owed cleanup deletes an undecodable covered vector row in either UUID spelling, for a bad index or a non-text model.
    @Test(arguments: [
        (false, "vector_index", TypedValue.int(-1)),
        (true, "vector_index", TypedValue.int(-1)),
        (false, "model_id", TypedValue.blob(Data([0xFF]))),
        (true, "model_id", TypedValue.blob(Data([0xFF])))
    ])
    func expungeDeletesUndecodableCoveredVector(_ upper: Bool, _ column: String, _ corrupt: TypedValue) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("undecodable-vector")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let helpers = CorpusErasurePhaseBReAddTests()
            let chunks = try await helpers.chunkRows(device.storage, source: sourceS)
            let id = try #require(chunks.compactMap { helpers.uuidValue($0["id"]) }.first)
            let spelling = upper ? id.uuidString.uppercased() : id.uuidString.lowercased()
            let predicate = StoragePredicate.and([
                .eq(Column(table: "vectors", name: "item_id"), .text(id.uuidString)),
                .eq(Column(table: "vectors", name: "vector_index"), .int(0))
            ])
            let changed = try await device.storage.rowStore.update(
                table: "vectors", values: ["item_id": .text(spelling), column: corrupt], where: predicate)
            try #require(changed > 0)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let remaining = try await device.storage.rowStore.query(
                table: "vectors", where: .in(Column(table: "vectors", name: "item_id"),
                    [.text(id.uuidString.lowercased()), .text(id.uuidString.uppercased())]),
                orderBy: [], limit: nil, offset: nil)
            #expect(remaining.isEmpty)
        }
    }
}
