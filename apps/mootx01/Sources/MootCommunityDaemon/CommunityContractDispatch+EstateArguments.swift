// CommunityContractDispatch+EstateArguments.swift
// Fail-closed argument parsers for the estate-lifecycle tools.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Argument parsers (fail-closed)
    //
    // Each parser enforces:
    //   1. arguments is an object (.object case).
    //   2. No unexpected fields — unknown field → invalidParams.
    //   3. Required fields are present and valid.
    //
    // The contract type names (Empty, NameArguments, etc.) live in
    // apps/mootx01/Contracts/community-1.1/contract.json; these parsers implement
    // those shapes.

    /// Empty: `{}`. Rejects any field (including nulls).
    func validateEmpty(_ arguments: JSONValue, tool: String) throws {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an empty object")
        }
        if !fields.isEmpty {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unexpected argument field(s): \(fields.keys.sorted().joined(separator: ", "))")
        }
    }

    /// NameArguments: `{"name": <nonempty-string>}`.
    func parseName(_ arguments: JSONValue, tool: String) throws -> String {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["name"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let name) = fields["name"], !name.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'name' must be a non-empty string")
        }
        return name
    }

    /// EstateIDArguments: `{"estateID": <uuid-string>}`.
    func parseEstateID(_ arguments: JSONValue, tool: String) throws -> UUID {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["estateID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let raw) = fields["estateID"],
              let uuid = UUID(uuidString: raw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'estateID' must be a valid UUID string")
        }
        return uuid
    }

    /// PlanIDArguments: `{"planID": <uuid-string>}`.
    func parsePlanID(_ arguments: JSONValue, tool: String) throws -> UUID {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["planID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let raw) = fields["planID"],
              let uuid = UUID(uuidString: raw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'planID' must be a valid UUID string")
        }
        return uuid
    }

    /// ChoiceIDArguments: `{"choiceID": <nonempty-string>}`.
    func parseChoiceID(_ arguments: JSONValue, tool: String) throws -> String {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["choiceID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let choiceID) = fields["choiceID"], !choiceID.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'choiceID' must be a non-empty string")
        }
        return choiceID
    }

    /// OperationIDArguments: `{"operationID": <uuid-string>}`.
    func parseOperationID(_ arguments: JSONValue, tool: String) throws -> UUID {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["operationID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let raw) = fields["operationID"],
              let uuid = UUID(uuidString: raw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'operationID' must be a valid UUID string")
        }
        return uuid
    }
}
