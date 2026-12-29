import Testing
import LocusKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite struct QuiescedMaintenanceReadsTests {
    @Test(arguments: HandleRead.allCases) private func quiescedHandleRead(_ read: HandleRead) async throws {
        try await checkQuiesced { try await read.run($0, $1) }
    }

    @Test(arguments: HandleRead.allCases) private func drainingHandleRead(_ read: HandleRead) async throws {
        try await checkQuiesced(draining: true) { try await read.run($0, $1) }
    }

    @Test(arguments: HandleRead.allCases) private func mountedHandleRead(_ read: HandleRead) async throws {
        try await checkMounted { try await read.run($0, $1) }
    }

    @Test(arguments: HandleRead.allCases) private func closedHandleRead(_ read: HandleRead) async throws {
        try await checkClosed { try await read.run($0, $1) }
    }

    private func checkQuiesced(
        draining: Bool = false,
        _ read: (GeniusLocusKit, EstateHandle) async throws -> Void
    ) async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "quiesced-maintenance-reads")
        if draining {
            await kit.forceMountState(.draining, for: handle)
        } else {
            try await kit.quiesce(handle)
        }
        let generation = await kit.recallGenerations[handle] ?? 0

        await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)) {
            try await read(kit, handle)
        }
        let after = await kit.recallGenerations[handle] ?? 0
        #expect(after == generation)
    }

    private func checkMounted(
        _ read: (GeniusLocusKit, EstateHandle) async throws -> Void
    ) async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "mounted-maintenance-reads")
        let generation = await kit.recallGenerations[handle] ?? 0

        try await read(kit, handle)
        let after = await kit.recallGenerations[handle] ?? 0
        #expect(after == generation)
    }

    private func checkClosed(
        closing: Bool = false,
        _ read: (GeniusLocusKit, EstateHandle) async throws -> Void
    ) async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "closed-maintenance-reads")
        try await kit.close(handle)
        if closing {
            await kit.forceMountState(.draining, for: handle)
        }
        let generation = await kit.recallGenerations[handle] ?? 0
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await read(kit, handle)
        }
        let after = await kit.recallGenerations[handle] ?? 0
        #expect(after == generation)
    }

    @Test func quiescedAllDrawersUnlimited() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.allDrawers(in: handle)
        }
    }

    @Test func drainingAllDrawersUnlimited() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle)
        }
    }

    @Test func mountedAllDrawersUnlimited() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.allDrawers(in: handle)
        }
    }

    @Test func closedAllDrawersUnlimited() async throws {
        try await checkClosed { kit, handle in
            _ = try await kit.allDrawers(in: handle)
        }
    }

    @Test func closingAllDrawersUnlimited() async throws {
        try await checkClosed(closing: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle)
        }
    }

    @Test func quiescedAllDrawersHydrated() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        }
    }

    @Test func drainingAllDrawersHydrated() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        }
    }

    @Test func mountedAllDrawersHydrated() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        }
    }

    @Test func closedAllDrawersHydrated() async throws {
        try await checkClosed { kit, handle in
            _ = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        }
    }

    @Test func closingAllDrawersHydrated() async throws {
        try await checkClosed(closing: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        }
    }

    @Test func quiescedAllTunnels() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.allTunnels(in: handle)
        }
    }

    @Test func drainingAllTunnels() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.allTunnels(in: handle)
        }
    }

    @Test func mountedAllTunnels() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.allTunnels(in: handle)
        }
    }

    @Test func closedAllTunnels() async throws {
        try await checkClosed { kit, handle in
            _ = try await kit.allTunnels(in: handle)
        }
    }

    @Test func closingAllTunnels() async throws {
        try await checkClosed(closing: true) { kit, handle in
            _ = try await kit.allTunnels(in: handle)
        }
    }

    @Test func quiescedRecallKGFactsBackground() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.recallKGFactsBackground(handle)
        }
    }

    @Test func drainingRecallKGFactsBackground() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.recallKGFactsBackground(handle)
        }
    }

    @Test func mountedRecallKGFactsBackground() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.recallKGFactsBackground(handle)
        }
    }

    @Test func closedRecallKGFactsBackground() async throws {
        try await checkClosed { kit, handle in
            _ = try await kit.recallKGFactsBackground(handle)
        }
    }

    @Test func closingRecallKGFactsBackground() async throws {
        try await checkClosed(closing: true) { kit, handle in
            _ = try await kit.recallKGFactsBackground(handle)
        }
    }

    @Test func quiescedAllDrawers() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.allDrawers(in: handle, limit: 10)
        }
    }

    @Test func drainingAllDrawers() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle, limit: 10)
        }
    }

    @Test func mountedAllDrawers() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.allDrawers(in: handle, limit: 10)
        }
    }

    @Test func closingAllDrawers() async throws {
        try await checkClosed(closing: true) { kit, handle in
            _ = try await kit.allDrawers(in: handle, limit: 10)
        }
    }

    @Test func quiescedRecallLearnedReferences() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.recallLearnedReferences(handle)
        }
    }

    @Test func drainingRecallLearnedReferences() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.recallLearnedReferences(handle)
        }
    }

    @Test func mountedRecallLearnedReferences() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.recallLearnedReferences(handle)
        }
    }

    @Test func quiescedQidPendingDrawers() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.qidPendingDrawers(in: handle, limit: 10)
        }
    }

    @Test func drainingQidPendingDrawers() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.qidPendingDrawers(in: handle, limit: 10)
        }
    }

    @Test func mountedQidPendingDrawers() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.qidPendingDrawers(in: handle, limit: 10)
        }
    }

    @Test func quiescedCurrentAuditLog() async throws {
        try await checkQuiesced { kit, handle in
            _ = try await kit.currentAuditLog(in: handle)
        }
    }

    @Test func drainingCurrentAuditLog() async throws {
        try await checkQuiesced(draining: true) { kit, handle in
            _ = try await kit.currentAuditLog(in: handle)
        }
    }

    @Test func mountedCurrentAuditLog() async throws {
        try await checkMounted { kit, handle in
            _ = try await kit.currentAuditLog(in: handle)
        }
    }
}
