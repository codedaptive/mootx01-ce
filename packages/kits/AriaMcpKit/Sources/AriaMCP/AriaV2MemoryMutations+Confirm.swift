// The v2 mutation `moot_confirm_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func confirm(_ request: AriaV2ConfirmMemoryRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        // Same rule as update(_:): MemoryNotFoundError → no dereference; any
        // other resolution failure, the user-only proposal refusal or a
        // lower-kit failure → dereference fires.
        let drawer: Drawer
        do {
            drawer = try await gatedDrawer(request.memoryID)
        } catch is MemoryNotFoundError {
            return notFoundRefusal("moot_confirm_memory")
        } catch {
            await context.usageLedger.recordDereferenced(
                [request.memoryID], estateID: context.estateID,
                callerID: context.serverIdentity, at: context.now())
            return unavailable("moot_confirm_memory")
        }
        await context.usageLedger.recordDereferenced(
            [request.memoryID], estateID: context.estateID,
            callerID: context.serverIdentity, at: context.now())
        // Read after the ceiling gate, as in update(_:): the refusal reveals
        // only the lifecycle of a row the caller may read.
        if AriaV2MemoryUserOnlyGate.isProposal(state: drawer.state, trust: drawer.trust),
           !AriaV2MemoryUserOnlyGate.isTrustedUser(context) {
            return AriaV2MemoryUserOnlyGate.envelope(
                tool: "moot_confirm_memory", AriaV2MemoryUserOnlyGate.confirmRefusal(path: "memory_id"))
        }
        do {
            try await kit.mutate(handle, .init(rowID: drawer.id, kind: .confirm), now: context.now())
            return success(tool: "moot_confirm_memory", AriaV2MemoryMutationConfirmation.confirm(
                arguments: .object(["memory_id": .string(id(request.memoryID))]),
                server: .object(["memory_id": .string(id(request.memoryID)), "mutation": .string("confirm")])))
        } catch { return refusal("moot_confirm_memory", verb: "confirm", error: error) }
    }
}
