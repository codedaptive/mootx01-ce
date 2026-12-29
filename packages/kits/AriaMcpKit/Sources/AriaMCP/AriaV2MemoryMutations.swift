// The v2 memory mutations: fields, argument entry points, estate check and id
// spelling. Each mutation is in its own AriaV2MemoryMutations+*.swift file.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

/// Direct typed mutation adapter. It never invokes a legacy runner or parses
/// a legacy result. The selected surface supplies the context and is still
/// responsible for registering these operations.
public struct AriaV2MemoryMutations: Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let context: AriaV2MemoryOperationContext

    public init(kit: GeniusLocusKit, handle: EstateHandle, context: AriaV2MemoryOperationContext) {
        self.kit = kit
        self.handle = handle
        self.context = context
    }

    public func update(arguments: JSONValue) async throws -> JSONValue { try await update(.init(arguments: arguments)) }
    public func withdraw(arguments: JSONValue) async throws -> JSONValue { try await withdraw(.init(arguments: arguments)) }
    public func erase(arguments: JSONValue) async throws -> JSONValue { try await erase(.init(arguments: arguments)) }
    public func confirm(arguments: JSONValue) async throws -> JSONValue { try await confirm(.init(arguments: arguments)) }
    public func move(arguments: JSONValue) async throws -> JSONValue { try await move(.init(arguments: arguments)) }
    public func link(arguments: JSONValue) async throws -> JSONValue { try await link(.init(arguments: arguments)) }
    public func review(arguments: JSONValue) async throws -> JSONValue { try await review(.init(arguments: arguments)) }

    func validateEstate(_ requested: UUID?) throws {
        guard (requested == nil || requested == context.estateID), context.estateID == handle.estateUUID else {
            throw AriaV2InvalidArgument(path: "estate_id", message: "The requested estate is not available to this caller.").jsonRPCError
        }
    }

    func id(_ value: UUID) -> String { AriaV2ArgumentDecoder.canonicalUUID(value) }
}
