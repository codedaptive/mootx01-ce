// The v2 mutation `moot_update_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func update(_ request: AriaV2UpdateMemoryRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        if request.mutation == "accept",
           !AriaV2MemoryUserOnlyGate.isTrustedUser(context) {
            return AriaV2MemoryUserOnlyGate.envelope(tool: "moot_update_memory", AriaV2MemoryUserOnlyGate.acceptRefusal())
        }
        // Rule: dereference fires for every outcome EXCEPT NotFound and the
        // user-only accept refusal above, which is decided before any read.
        // NotFound (absent or above-ceiling) means the caller was never entitled
        // to name this row — no reward trace.  Any other resolution failure
        // (estate not open, coordinator unavailability) still fires the dereference:
        // the caller demonstrated entitlement at recall time, and a backend
        // failure does not revoke it.  The same rule applies to every outcome
        // after the ceiling is cleared (the user-only proposal refusal, a
        // lower-kit failure) — the entitlement stands.
        let drawer: Drawer
        do {
            drawer = try await gatedDrawer(request.memoryID)
        } catch is MemoryNotFoundError {
            return notFoundRefusal("moot_update_memory")
        } catch {
            // Non-NotFound resolution failure.  Dereference fires before returning.
            await context.usageLedger.recordDereferenced(
                [request.memoryID], estateID: context.estateID,
                callerID: context.serverIdentity, at: context.now())
            return unavailable("moot_update_memory")
        }
        // Ceiling cleared.  Dereference fires before the lower-kit call so that
        // a write failure unrelated to sensitivity still records the entitlement.
        await context.usageLedger.recordDereferenced(
            [request.memoryID], estateID: context.estateID,
            callerID: context.serverIdentity, at: context.now())
        // The proposal is read only after the ceiling gate, so absent and
        // above-ceiling rows stay memory_not_found: the refusal reveals only the
        // lifecycle of a row the caller may read.
        if request.mutation == "confirm",
           AriaV2MemoryUserOnlyGate.isProposal(state: drawer.state, trust: drawer.trust),
           !AriaV2MemoryUserOnlyGate.isTrustedUser(context) {
            return AriaV2MemoryUserOnlyGate.envelope(
                tool: "moot_update_memory", AriaV2MemoryUserOnlyGate.confirmRefusal(path: "mutation"))
        }
        do {
            try await kit.mutate(handle, .init(
                rowID: drawer.id,
                kind: try request.lowerKind(),
                payload: request.note
            ), now: context.now())
            return success(tool: "moot_update_memory", AriaV2MemoryMutationConfirmation.update(
                arguments: .object(["memory_id": .string(id(request.memoryID)), "mutation": .string(request.mutation)]),
                server: .object(["memory_id": .string(id(request.memoryID)), "mutation": .string(request.mutation)])))
        } catch { return refusal("moot_update_memory", verb: request.mutation, error: error) }
    }
}
