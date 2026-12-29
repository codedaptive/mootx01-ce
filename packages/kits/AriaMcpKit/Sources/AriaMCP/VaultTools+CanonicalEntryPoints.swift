// VaultTools+CanonicalEntryPoints.swift
// Canonical-string launch entry points for the selected v2 provider, and scope parsing.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib
import VaultKit

extension VaultTools {

    /// Canonical-string entry point for the selected v2 provider.  Parsing is
    /// shared with v1 rather than permitting a second scope vocabulary.
    static func launchExport(
        kit: GeniusLocusKit, handle: EstateHandle, vaultURL: URL,
        scopeName: String?, jobRegistry: VaultJobRegistry
    ) async throws -> VaultJobLaunch {
        let scope = try parseScope(scopeName.map(JSONValue.string))
        return try await launchExport(
            kit: kit, handle: handle, vaultURL: vaultURL,
            scope: scope, jobRegistry: jobRegistry)
    }

    /// Canonical-string entry point for the selected v2 provider.  The mode is
    /// encode speed only; write strategy remains owned by VaultBridge.
    static func launchImport(
        kit: GeniusLocusKit, handle: EstateHandle, vaultURL: URL,
        modeName: String?, jobRegistry: VaultJobRegistry
    ) async throws -> VaultJobLaunch {
        let mode: EncodeSpeed
        switch (modeName ?? "foreground").lowercased() {
        case "foreground": mode = .foreground
        case "background": mode = .background
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "mode must be \"foreground\" or \"background\"; omit it to use the default (foreground)")
        }
        return try await launchImport(
            kit: kit, handle: handle, vaultURL: vaultURL,
            mode: mode, jobRegistry: jobRegistry)
    }

    /// Parse the optional `scope` argument to a `VaultExportScope`.
    ///
    /// - Returns the named scope, or `.exportable` when the argument is absent
    ///   (a default disk export writes only exportable-marked rows).
    /// - Throws `JSONRPCError.invalidParams` when the argument is present but
    ///   names an unknown scope. Clear error surfaces to the MCP client.
    private static func parseScope(_ value: JSONValue?) throws -> VaultExportScope {
        guard let strValue = value?.stringValue, !strValue.isEmpty else {
            return .exportable   // absent or empty → default
        }
        guard let scope = VaultExportScope(rawValue: strValue) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown export scope '\(strValue)'. " +
                    "Valid values: \(VaultExportScope.allCases.map(\.rawValue).joined(separator: ", "))")
        }
        return scope
    }
}
