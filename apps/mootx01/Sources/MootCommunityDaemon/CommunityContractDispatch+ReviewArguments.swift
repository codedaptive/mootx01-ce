// CommunityContractDispatch+ReviewArguments.swift
// Fail-closed argument parsers for the review tools.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Review argument parsers

    /// ReviewKindArguments: `{"kind": <ReviewKind>}`.
    func parseReviewKind(_ arguments: JSONValue, tool: String) throws -> ReviewKind {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["kind"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let kindRaw) = fields["kind"],
              let kind = ReviewKind(rawValue: kindRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'kind' must be one of: morning, endOfDay, weekly")
        }
        return kind
    }

    /// ReviewActionArguments: `{"actionID": <uuid>, "sessionID": <uuid>}`.
    func parseReviewActionArguments(_ arguments: JSONValue, tool: String) throws -> (UUID, UUID) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["actionID", "sessionID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let actionIDRaw) = fields["actionID"],
              let actionID = UUID(uuidString: actionIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'actionID' must be a valid UUID string")
        }
        guard case .string(let sessionIDRaw) = fields["sessionID"],
              let sessionID = UUID(uuidString: sessionIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'sessionID' must be a valid UUID string")
        }
        return (actionID, sessionID)
    }

    /// DuplicateResolutionArguments: `{"groupID": <uuid>, "choiceID": <uuid>, "sessionID": <uuid>}`.
    func parseDuplicateResolutionArguments(_ arguments: JSONValue) throws -> (UUID, UUID, UUID) {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_review_resolve_duplicate: arguments must be an object")
        }
        let known: Set<String> = ["groupID", "choiceID", "sessionID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_review_resolve_duplicate: unknown argument field '\(key)'")
        }
        guard case .string(let groupIDRaw) = fields["groupID"],
              let groupID = UUID(uuidString: groupIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_review_resolve_duplicate: 'groupID' must be a valid UUID string")
        }
        guard case .string(let choiceIDRaw) = fields["choiceID"],
              let choiceID = UUID(uuidString: choiceIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_review_resolve_duplicate: 'choiceID' must be a valid UUID string")
        }
        guard case .string(let sessionIDRaw) = fields["sessionID"],
              let sessionID = UUID(uuidString: sessionIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_review_resolve_duplicate: 'sessionID' must be a valid UUID string")
        }
        return (groupID, choiceID, sessionID)
    }

    /// SessionIDArguments: `{"sessionID": <uuid>}`.
    func parseSessionID(_ arguments: JSONValue, tool: String) throws -> UUID {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): arguments must be an object")
        }
        let known: Set<String> = ["sessionID"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): unknown argument field '\(key)'")
        }
        guard case .string(let raw) = fields["sessionID"],
              let sessionID = UUID(uuidString: raw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "\(tool): 'sessionID' must be a valid UUID string")
        }
        return sessionID
    }
}
