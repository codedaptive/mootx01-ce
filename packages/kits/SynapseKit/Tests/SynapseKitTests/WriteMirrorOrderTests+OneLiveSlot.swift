// WriteMirrorOrderTests+OneLiveSlot.swift
//
// WriteMirrorOrderTests gate 4: one live slot per key. The suite: WriteMirrorOrderTests.swift; its
// helpers: WriteMirrorOrderTests+Fixtures.swift and +Seeding.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension WriteMirrorOrderTests {
    // MARK: - Gate 4: one live slot per key

    @Test("Gate 4: a write landing between another write's retire and add leaves one live slot at the key")
    func interleavedRemoveAddLeavesOneLiveSlot() async throws {
        let (storage, store, _) = try await seedExact()
        let liveBefore = await store.liveFloatCount(for: Self.modelID)
        let second = SecondWrite()
        let b = vectorB
        await store._armWriteMirrorInterleave(at: .floatApply) { s in
            let task = Task {
                do {
                    try await s.addPayload(
                        itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: b),
                        modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
                } catch {
                    await second.finish()
                    throw error
                }
                await second.finish()
            }
            await second.hold(task)
            // Poll for the second write to finish or queue behind this mirror;
            // after 500 attempts, continue even if neither condition is met.
            for _ in 0..<500 {
                if await second.isDone { return }
                if await s._writeMirrorTurnWaiterCount() > 0 { return }
                try await Task.sleep(for: .milliseconds(10))
            }
        }
        try await store.addPayload(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: vectorA),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        try await second.wait()

        let slots = await store.floatIndexLiveSlotCount(itemID: Self.key, vectorIndex: 0, modelID: Self.modelID)
        #expect(slots == 1, "gate 4: the key must hold one live slot in the float index; got \(String(describing: slots))")
        #expect(await store.liveFloatCount(for: Self.modelID) == liveBefore,
            "gate 4: two replacements of a live key must leave the live float count unchanged")
        try await expectServesB(store, metric: .l2, "gate 4")
        await storage.close()
    }
}
