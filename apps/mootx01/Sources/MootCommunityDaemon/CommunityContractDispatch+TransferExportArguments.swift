// CommunityContractDispatch+TransferExportArguments.swift
// Fail-closed parsers for the transfer export arguments and the shared job ID.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    func parseTransferDestinationArguments(_ arguments: JSONValue) throws -> (Data, String) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_destination: arguments must be an object")
        }
        let known: Set<String> = ["bookmark", "fileName"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_destination: unknown argument field '\(key)'")
        }
        guard case .string(let bookmarkBase64) = fields["bookmark"],
              !bookmarkBase64.isEmpty,
              let bookmarkData = Data(base64Encoded: bookmarkBase64) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_destination: 'bookmark' must be a non-empty base64-encoded string")
        }
        guard case .string(let fileName) = fields["fileName"],
              !fileName.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_destination: 'fileName' must be a non-empty string")
        }
        return (bookmarkData, fileName)
    }

    /// ExportPlanArguments: `{"bookmark": <base64>, "fileName": <nonempty-string>, "scopeToken": <nonempty-string>}`.
    ///
    /// Fail-closed: unknown fields, wrong types, empty strings → invalidParams.
    func parseTransferExportPlanArguments(_ arguments: JSONValue) throws -> (Data, String, String) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_plan: arguments must be an object")
        }
        let known: Set<String> = ["bookmark", "fileName", "scopeToken"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_plan: unknown argument field '\(key)'")
        }
        guard case .string(let bookmarkBase64) = fields["bookmark"],
              !bookmarkBase64.isEmpty,
              let bookmarkData = Data(base64Encoded: bookmarkBase64) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_plan: 'bookmark' must be a non-empty base64-encoded string")
        }
        guard case .string(let fileName) = fields["fileName"],
              !fileName.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_plan: 'fileName' must be a non-empty string")
        }
        guard case .string(let scopeToken) = fields["scopeToken"],
              !scopeToken.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_transfer_export_plan: 'scopeToken' must be a non-empty string")
        }
        return (bookmarkData, fileName, scopeToken)
    }

    /// JobIDArguments: `{"jobID": <nonempty-string>}`.
    ///
    /// Shared by jobStatus and jobCancel.
    /// Fail-closed: unknown fields, wrong types → invalidParams.
    func parseJobIDArguments(_ arguments: JSONValue, tool: String) throws -> String {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["jobID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let jobID) = fields["jobID"],
              !jobID.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'jobID' must be a non-empty string")
        }
        return jobID
    }
}
