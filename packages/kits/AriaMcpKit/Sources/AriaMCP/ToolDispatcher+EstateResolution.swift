import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

extension ToolDispatcher {
    /// Resolve the estate a direct tool call targets from its `estateID` argument.
    ///
    /// Omitted `estateID` → default estate.
    ///
    /// Direct MCP tools are intentionally default-estate only. Additional registered
    /// estates are addressable through the catalog's grant-authorized
    /// `moot_federated_recall`, not through this argument; the public wire argument
    /// is `estate_id`, which the v2 gates check. Allowing `estateID` to target any
    /// registered estate would bypass the federation grant gate; therefore a present
    /// `estateID` is accepted only when it names the default estate.
    ///
    /// This is a security gate: it keeps a prompt-injected agent from routing
    /// reads/writes to estates the caller is not explicitly authorized to access
    /// through the federation surface.
    func resolveHandle(_ args: [String: JSONValue]) throws -> EstateHandle {
        guard let value = args["estateID"] else { return handle }
        guard let raw = value.stringValue else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "estateID must be a UUID string; omit it to use the default estate"
            )
        }
        guard let uuid = UUID(uuidString: raw) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Malformed estateID (not a UUID): \(raw)"
            )
        }
        guard estates[uuid] != nil else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown estateID: \(raw)"
            )
        }
        guard uuid == handle.estateUUID else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Direct estateID routing is limited to the default estate; use moot_federated_recall for grant-authorized cross-estate reads."
            )
        }
        return handle
    }

    /// Resolve the estate named by the `estateID` argument among all registered estates.
    ///
    /// An omitted `estateID` resolves to the default estate. A present value that is
    /// not a string, JSON `null` included, is refused with the same `invalidParams`
    /// text as `resolveHandle`; a malformed UUID or an unregistered estate is refused
    /// with `resolveHandle`'s texts too. Unlike `resolveHandle`, any registered estate
    /// is returned, not only the default estate.
    internal func resolveAnyRegistered(_ args: [String: JSONValue]) throws -> EstateHandle {
        guard let value = args["estateID"] else { return handle }
        guard let raw = value.stringValue else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "estateID must be a UUID string; omit it to use the default estate"
            )
        }
        guard let uuid = UUID(uuidString: raw) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Malformed estateID (not a UUID): \(raw)"
            )
        }
        guard let resolved = estates[uuid] else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown estateID: \(raw)"
            )
        }
        return resolved
    }
}
