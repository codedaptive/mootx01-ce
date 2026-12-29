// The v2 mutation `moot_withdraw_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func withdraw(_ request: AriaV2WithdrawMemoryRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        // Same rule as update(_:): MemoryNotFoundError → no dereference;
        // any other resolution failure or lower-kit failure → dereference fires.
        let storedID: String
        do {
            storedID = try await gatedStoredMemoryID(request.memoryID)
        } catch is MemoryNotFoundError {
            return notFoundRefusal("moot_withdraw_memory")
        } catch {
            await context.usageLedger.recordDereferenced(
                [request.memoryID], estateID: context.estateID,
                callerID: context.serverIdentity, at: context.now())
            return unavailable("moot_withdraw_memory")
        }
        await context.usageLedger.recordDereferenced(
            [request.memoryID], estateID: context.estateID,
            callerID: context.serverIdentity, at: context.now())
        do {
            try await kit.withdraw(handle, .init(rowID: storedID, reason: request.reason), now: context.now())
            return success(tool: "moot_withdraw_memory", AriaV2MemoryMutationConfirmation.withdraw(
                arguments: .object(["memory_id": .string(id(request.memoryID))]),
                server: .object(["memory_id": .string(id(request.memoryID))])))
        } catch { return refusal("moot_withdraw_memory", verb: "withdraw", error: error) }
    }
}
