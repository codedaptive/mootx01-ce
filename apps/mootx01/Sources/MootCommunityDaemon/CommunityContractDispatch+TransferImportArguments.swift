// CommunityContractDispatch+TransferImportArguments.swift
// Fail-closed parsers for the transfer import arguments and the shared plan token.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Transfer argument parsers (CORE-07)

    /// ImportSourceArguments: `{"bookmark": <base64>, "displayName": <nonempty-string>}`.
    ///
    /// Fail-closed: unknown fields, wrong types, empty strings → invalidParams.
    /// The bookmark is decoded from base64 to Data (raw bytes) before routing.
    func parseTransferSourceArguments(_ arguments: JSONValue) throws -> (Data, String) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_source: arguments must be an object")
        }
        let known: Set<String> = ["bookmark", "displayName"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_source: unknown argument field '\(key)'")
        }
        guard case .string(let bookmarkBase64) = fields["bookmark"],
              !bookmarkBase64.isEmpty,
              let bookmarkData = Data(base64Encoded: bookmarkBase64) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_source: 'bookmark' must be a non-empty base64-encoded string")
        }
        guard case .string(let displayName) = fields["displayName"],
              !displayName.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_source: 'displayName' must be a non-empty string")
        }
        return (bookmarkData, displayName)
    }

    /// ImportPlanArguments: `{"bookmark": <base64>}`.
    ///
    /// Fail-closed: unknown fields, wrong types → invalidParams.
    func parseTransferPlanArguments(_ arguments: JSONValue) throws -> Data {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_plan: arguments must be an object")
        }
        let known: Set<String> = ["bookmark"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_plan: unknown argument field '\(key)'")
        }
        guard case .string(let bookmarkBase64) = fields["bookmark"],
              !bookmarkBase64.isEmpty,
              let bookmarkData = Data(base64Encoded: bookmarkBase64) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_import_plan: 'bookmark' must be a non-empty base64-encoded string")
        }
        return bookmarkData
    }

    /// PlanTokenArguments: `{"planToken": <nonempty-string>}`.
    ///
    /// Shared by importExecute and exportExecute.
    /// Fail-closed: unknown fields, wrong types → invalidParams.
    func parsePlanTokenArguments(_ arguments: JSONValue, tool: String) throws -> String {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["planToken"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let planToken) = fields["planToken"],
              !planToken.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'planToken' must be a non-empty string")
        }
        return planToken
    }

    /// ExportDestinationArguments: `{"bookmark": <base64>, "fileName": <nonempty-string>}`.
    ///
}
