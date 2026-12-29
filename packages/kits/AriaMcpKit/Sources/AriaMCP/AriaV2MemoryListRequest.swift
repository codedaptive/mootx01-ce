// The strict decoded request of `moot_memory_list`.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit
import ServingLib

/// Strict request shape used by the selected v2 surface.
public struct AriaV2MemoryListRequest: Sendable, Equatable {
    public static let toolName = "moot_memory_list"
    public static let defaultLimit = 200
    public static let maximumLimit = 200

    public let wing: String
    public let room: String?
    public let filter: String?
    public let limit: Int
    public let cursor: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "wing", "room", "filter", "limit", "cursor", "estate_id",
        ])
        wing = try Self.nonEmpty(try decoder.requireString("wing"), path: "wing")
        if let rawRoom = try decoder.optionalString("room") {
            room = rawRoom.isEmpty ? nil : rawRoom
        } else {
            room = nil
        }
        // The filter is a selector only: it narrows the rows listed and adds no
        // fields to them. 'exportable' is the public adjective alone (see the
        // snapshot provider), not the bulk-export posture.
        switch try decoder.optionalString("filter") {
        case nil:
            filter = nil
        case "missing_subject":
            filter = "missing_subject"
        case "exportable":
            filter = "exportable"
        case .some:
            throw AriaV2InvalidArgument(
                path: "filter",
                message: "Argument 'filter' must be 'missing_subject' or 'exportable' when supplied.",
                allowed: ["missing_subject", "exportable"],
                correction: "use 'missing_subject' or 'exportable' as the filter value"
            ).jsonRPCError
        }
        if let rawLimit = try decoder.optionalInteger("limit") {
            guard rawLimit >= 1, rawLimit <= Int64(Self.maximumLimit) else {
                throw AriaV2InvalidArgument(
                    path: "limit",
                    message: "Argument 'limit' must be between 1 and \(Self.maximumLimit).").jsonRPCError
            }
            limit = Int(rawLimit)
        } else {
            limit = Self.defaultLimit
        }
        if let rawCursor = try decoder.optionalString("cursor") {
            cursor = try Self.nonEmpty(rawCursor, path: "cursor")
        } else {
            cursor = nil
        }
        estateID = try decoder.optionalUUID("estate_id")
    }

    private static func nonEmpty(_ value: String, path: String) throws -> String {
        guard !value.isEmpty else {
            throw AriaV2InvalidArgument(
                path: path,
                message: "Argument '\(path)' must not be empty.").jsonRPCError
        }
        return value
    }
}
