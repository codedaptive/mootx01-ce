// GateRejectionMessageTests+Corrections.swift: correction mutations on withdrawn and pending memories are gate-refused and write nothing.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension GateRejectionMessageTests {

    // MARK: - Correction refusals on non-active memories

    /// The storage row id of the drawer that `memoryID` names, in the spelling
    /// the row store holds it under. Both sides parse as UUIDs, so the letter
    /// case of either spelling does not matter.
    private func storedRowID(_ kit: GeniusLocusKit, _ handle: EstateHandle, memoryID: String) async throws -> String {
        let wanted = try #require(UUID(uuidString: memoryID))
        let drawers = try await kit.allDrawers(in: handle)
        return try #require(drawers.first { UUID(uuidString: $0.id) == wanted }).id
    }

    /// A sensitivity correction on a withdrawn memory is answered by the gate:
    /// `gate_refused`, naming the drawer's current state, with no write. LocusKit
    /// refuses every correction on a non-active drawer, and the refusal reaches
    /// this surface as the gate's answer.
    @Test func correctionOnWithdrawnMemoryIsGateRefused() async throws {
        let fixture = try await makeEstate()
        let id = try await fileActiveMemory(fixture.dispatcher)
        let withdrawn = try await fixture.dispatcher.dispatch(
            name: "moot_withdraw_memory",
            arguments: .object(["memory_id": .string(id)])
        )
        #expect(withdrawn.objectValue?["isError"]?.boolValue == false,
                "withdrawing an active memory must succeed; got: \(withdrawn)")

        let rowID = try await storedRowID(fixture.kit, fixture.handle, memoryID: id)
        let bitmapBefore = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: rowID)).adjectiveBitmap

        let result = try await fixture.dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(id),
                "mutation": .string("correct_sensitivity"),
                "sensitivity": .string("elevated"),
            ])
        )
        let message = "correct_sensitivity failed: the memory's current state (withdrawn) does not allow this mutation; check it with moot_memory_search"
        assertGateRejection(result, expectedPhrase: message)
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["message"] == JSONValue.string(message), "got: \(result)")
        #expect(error?["retryable"] == JSONValue.bool(false), "got: \(result)")

        let bitmapAfter = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: rowID)).adjectiveBitmap
        #expect(bitmapAfter == bitmapBefore, "a refused correction must write nothing")
    }

    /// An exportability correction on a pending memory is answered by the gate
    /// the same way. The drawer is put into pending by a raw write of the state
    /// bits (`adjectiveBitmap` low six bits set to pending, the other bits kept),
    /// so the test does not depend on any verb that reaches pending.
    @Test func correctionOnPendingMemoryIsGateRefused() async throws {
        let fixture = try await makeEstate()
        let id = try await fileActiveMemory(fixture.dispatcher)
        let rowID = try await storedRowID(fixture.kit, fixture.handle, memoryID: id)

        let held = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: rowID)).adjectiveBitmap
        let pendingBitmap = (held & ~0x3F) | Int64(LocusKit.State.pending.rawValue)
        try await fixture.storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers",
                values: ["adjectiveBitmap": .bitmap(pendingBitmap)],
                where: .eq(Column(table: "drawers", name: "id"), .text(rowID)))
        }
        let pending = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: rowID))
        #expect(pending.state == LocusKit.State.pending, "the raw write must leave the drawer pending; got \(pending.state)")

        let result = try await fixture.dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(id),
                "mutation": .string("correct_exportability"),
                "exportability": .string("public"),
            ])
        )
        let message = "correct_exportability failed: the memory's current state (pending) does not allow this mutation; check it with moot_memory_search"
        assertGateRejection(result, expectedPhrase: message)
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["message"] == JSONValue.string(message), "got: \(result)")
        #expect(error?["retryable"] == JSONValue.bool(false), "got: \(result)")

        let after = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: rowID))
        #expect(after.adjectiveBitmap == pendingBitmap, "a refused correction must write nothing")
    }
}
