// The GeniusLocusKit memory backend: its fields, estate check and record builder.
// Its operations are in the AriaV2GeniusLocusMemoryBackend+*.swift files.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

/// Direct typed adapter for the current GeniusLocusKit/Estate APIs.  Its
/// initializer takes a non-optional `EstateHandle`, which tests and host
/// composition cannot manufacture as public values; those callers inject the
/// `AriaV2MemoryBackend` protocol instead.
public struct AriaV2GeniusLocusMemoryBackend: AriaV2MemoryBackend {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }

    func validateEstate(_ requested: UUID?, context: AriaV2MemoryOperationContext) throws {
        guard requested == nil || requested == context.estateID, context.estateID == handle.estateUUID else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "The requested estate is not available to this caller.")
        }
    }

    func record(for drawer: Drawer, authorized: Bool, tunnels: [AriaV2TunnelRow] = []) async throws -> AriaV2MemoryRecord {
        let names: [String: (wing: String, room: String)]
        do {
            names = try await kit.resolveNodeNames(handle, parentNodeIds: [drawer.parentNodeId])
        } catch {
            throw AriaV2MemoryPlacementUnavailable(underlying: error)
        }
        let location = names[drawer.parentNodeId] ?? (wing: "", room: "")
        guard let memoryID = UUID(uuidString: drawer.id) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "The estate returned a non-UUID memory identifier.")
        }
        return AriaV2MemoryRecord(
            memoryID: memoryID,
            subject: drawer.subject, content: drawer.content, wing: location.wing, room: location.room,
            filedAt: drawer.filedAt, eventTime: drawer.eventTime, state: String(describing: drawer.state),
            trust: String(describing: drawer.trust), sensitivity: String(describing: drawer.adjectiveSensitivity),
            exportability: String(describing: drawer.exportability), confirmation: String(describing: drawer.confirmation),
            lineageID: drawer.lineageID, provenance: String(describing: drawer.sourceType),
            // context carries the drawer's subject so every compact search row exposes
            // the one-sentence assertion the user filed.
            context: drawer.subject,
            isAuthorized: authorized,
            tunnels: tunnels)
    }

}
