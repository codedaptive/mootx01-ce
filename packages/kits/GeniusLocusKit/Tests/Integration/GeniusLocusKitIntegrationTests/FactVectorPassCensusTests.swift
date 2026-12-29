// Swift only: the Rust fact-vector passes have no cancellation; Rust marks per page in fact_vector_pass_steps.rs `encode_owed_fact_vector_page`.
import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite struct FactVectorPassCensusTests {
    @Test("a fact pass cannot mark the census after close or reopen", arguments: [false, true])
    func factPassCloseDuringEncodeWritesNoCensus(reopened: Bool) async throws {
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let (kit, handle, estate, _) = try await makeKit(owner: "fact-pass-close")
        _ = try await addKGFact(kit, handle, subject: "owed fact")
        let encoder = CloseDuringFactEncoding {
            await kit.simulateFactEncodingClose(handle, reopened: reopened)
        }
        await kit.registerSpanEncoder(encoder, for: handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            _ = try await kit.encodeOwedFactVectors(handle, now: now)
        }
        #expect(await encoder.calls > 0)
        #expect(await kit.dutyCensusByHandle[handle] == nil)
        await kit.restoreFactEncodingEstate(estate, for: handle)
        try await kit.close(handle)
    }

    /// Rows: the call the encoder cancels from, the fact debt left, and whether
    /// `.spanEncode` is dirty. Cancelled from call 2, the first page wrote and
    /// marks the census; cancelled from call 1, no page wrote, so the census
    /// stays clean (a mark set at the start of the pass would fail this row).
    @Test("an interrupted fact pass marks the census only for the pages it wrote",
          arguments: [(2, 2, true), (1, 3, false)])
    func anInterruptedFactPassMarksSpanEncodePerWrittenPage(row: (cancelFromCall: Int, debt: Int, dirty: Bool)) async throws {
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let (kit, handle, estate, _) = try await makeKit(owner: "interrupted-fact-pass-\(row.cancelFromCall)")
        // Filed with no encoder registered: each fact owes its vectors.
        for subject in ["owed fact one", "owed fact two", "owed fact three"] {
            _ = try await addKGFact(kit, handle, subject: subject)
        }
        await kit.setTestEncoderBatchRead { _ in 1 }
        await kit.registerSpanEncoder(CancelFromCallEncoder(cancelFromCall: row.cancelFromCall), for: handle)
        // The span-encode duty counts only on an estate provisioned for the
        // encoder with a vector store (its prerequisites; `makeKit` registers
        // the store); without them `dutyDebt` answers 0 and
        // leaves the mark the registration set. A fresh count then leaves the
        // span-encode census clean before the pass.
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        _ = try await kit.dutyDebt(.spanEncode, in: handle, now: now)
        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)

        await #expect(throws: CancellationError.self) {
            _ = try await Task { try await kit.encodeOwedFactVectors(handle, now: now) }.value
        }

        #expect(try await estate.countFactVectorDebt() == row.debt, "the pages before the cancelling call wrote, the rest stayed owed")
        #expect((await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) == true) == row.dirty)
        try await kit.close(handle)
    }
}
