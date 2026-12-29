// AriaV2SimilarRecallRequest.swift — the moot_recall_similar request contract.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// The small v2 contract for the paraphrase door: nearest drawers by
/// whole-record LSA vector for a free-text question. Lane selection and
/// nearest-first ordering belong to the lower recipe; this boundary accepts
/// only the public inputs.
public struct AriaV2SimilarRecallRequest: Sendable, Equatable {
    public static let toolName = "moot_recall_similar"

    /// Smallest and largest accepted `limit`; the default applies when the
    /// caller omits it. Mirrored in the catalog schema.
    public static let minimumLimit: Int64 = 1
    public static let maximumLimit: Int64 = 50
    public static let defaultLimit: Int64 = 10

    public let query: String
    public let limit: Int
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["query", "limit", "estate_id"])
        let rawQuery = try decoder.requireString("query")
        let trimmedQuery = rawQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedQuery.isEmpty else {
            throw AriaV2InvalidArgument(
                path: "query",
                message: "Argument 'query' must not be empty.").jsonRPCError
        }
        // The lane embeds the caller's original query bytes. Trimming is
        // validation only.
        query = rawQuery
        let requestedLimit = try decoder.optionalInteger("limit") ?? Self.defaultLimit
        guard (Self.minimumLimit...Self.maximumLimit).contains(requestedLimit) else {
            throw AriaV2InvalidArgument(
                path: "limit",
                message: "Argument 'limit' must be between \(Self.minimumLimit) and \(Self.maximumLimit).").jsonRPCError
        }
        limit = Int(requestedLimit)
        estateID = try decoder.optionalUUID("estate_id")
    }
}
