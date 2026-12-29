// The v2 mutation `moot_move_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func move(_ request: AriaV2MoveMemoryRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        // Same rule as update(_:): MemoryNotFoundError → no dereference;
        // any other resolution failure or lower-kit failure → dereference fires.
        let storedID: String
        do {
            storedID = try await gatedStoredMemoryID(request.memoryID)
        } catch is MemoryNotFoundError {
            return notFoundRefusal("moot_move_memory")
        } catch {
            await context.usageLedger.recordDereferenced(
                [request.memoryID], estateID: context.estateID,
                callerID: context.serverIdentity, at: context.now())
            return unavailable("moot_move_memory")
        }
        await context.usageLedger.recordDereferenced(
            [request.memoryID], estateID: context.estateID,
            callerID: context.serverIdentity, at: context.now())
        do {
            try await kit.reanchor(handle, .init(rowID: storedID, toRoom: request.room, toWing: request.wing), now: context.now())
            return success(tool: "moot_move_memory", AriaV2MemoryMutationConfirmation.move(
                arguments: .object([
                    "memory_id": .string(id(request.memoryID)), "wing": .string(request.wing), "room": .string(request.room),
                ]),
                server: .object([
                    "memory_id": .string(id(request.memoryID)),
                    "placement": .object(["wing": .string(request.wing), "room": .string(request.room)]),
                ])))
        } catch { return refusal("moot_move_memory", verb: "move", error: error) }
    }
}
