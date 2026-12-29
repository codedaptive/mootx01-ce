// The v2 mutation `moot_link_memories`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func link(_ request: AriaV2LinkMemoriesRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        do {
            // Gate both endpoints through the sensitivity ceiling before writing any edge.
            // An absent or above-ceiling endpoint refuses with notFoundRefusal so the
            // caller cannot distinguish the two cases (oracle-closure). The proposed
            // path is gated identically — a proposed edge to a restricted row is refused
            // exactly like an active one. gatedDrawer returns a fully-hydrated Drawer so
            // parentNodeId is available for placement without a second estate call.
            let source = try await gatedDrawer(request.fromID)
            let target = try await gatedDrawer(request.toID)
            let names = try await kit.resolveNodeNames(handle, parentNodeIds: [source.parentNodeId, target.parentNodeId])
            guard let sourcePlacement = names[source.parentNodeId], let targetPlacement = names[target.parentNodeId] else {
                return unavailable("moot_link_memories")
            }
            let tunnel = try await kit.captureTunnel(handle, .init(
                sourceWing: sourcePlacement.wing, sourceRoom: sourcePlacement.room,
                targetWing: targetPlacement.wing, targetRoom: targetPlacement.room,
                label: request.evidence ?? request.relationship, addedBy: context.serverIdentity,
                sourceDrawerId: source.id, targetDrawerId: target.id,
                kind: try request.lowerKind(), originClass: .derived,
                // Active unless the caller asked for the adjudication path.
                lifecycle: request.proposed ? .proposed : .active
            ), now: context.now())
            guard let tunnelID = UUID(uuidString: tunnel.id) else { return unavailable("moot_link_memories") }
            var sent: [String: JSONValue] = [
                "from_id": .string(id(request.fromID)), "to_id": .string(id(request.toID)),
                "relationship": .string(request.relationship),
            ]
            if !request.proposedOmitted { sent["proposed"] = .bool(request.proposed) }
            return success(tool: "moot_link_memories", AriaV2MemoryMutationConfirmation.link(
                arguments: .object(sent),
                server: .object([
                    "tunnel_id": .string(id(tunnelID)), "from_id": .string(id(request.fromID)),
                    "to_id": .string(id(request.toID)), "kind": .string(request.relationship),
                    "lifecycle": .string(request.proposed ? "proposed" : "active"),
                ])))
        } catch is MemoryNotFoundError {
            // An absent or above-ceiling endpoint (oracle-closure: both produce the
            // same refusal so neither can be distinguished from the other).
            return notFoundRefusal("moot_link_memories")
        } catch { return refusal("moot_link_memories", verb: "link", error: error) }
    }
}
