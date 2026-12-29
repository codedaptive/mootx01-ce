import Testing
import Foundation
@testable import SynapseKit
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension FactVectorLifecycleTests {
    @Test("a busy foreground gate holds the retired-fact sweep until it is left")
    func aBusyGateHoldsTheRetiredFactSweep() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-held-by-gate")
        try await kit.ensureKGStore(for: handle, now: Self.now).withdrawKGFact(id: "fact-held-by-gate", changedBy: "test", now: Self.now)
        let estate = try await kit.estate(for: handle)

        kit.foregroundGate.enter()
        let held = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(), store: store, now: Self.now)
        kit.foregroundGate.leave()
        #expect(held == 0)
        #expect(try await rows(store, "fact-held-by-gate").count == 2)
        #expect(try await estate.countRetiredFactVectorHolders() == 1)

        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(), store: store, now: Self.now)

        #expect(try await rows(store, "fact-held-by-gate").isEmpty)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }
}
