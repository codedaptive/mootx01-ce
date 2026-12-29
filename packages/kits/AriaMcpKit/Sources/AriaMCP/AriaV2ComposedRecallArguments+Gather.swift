import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension AriaV2ComposedRecallArguments {
    // MARK: Gather

    /// One gather item: exactly one of `{search: …}` or `{chain: …}`.
    static func source(_ value: JSONValue, path: String) throws -> GatherSource {
        let (name, body) = try singleKey(value, path: path, allowed: ["search", "chain"])
        let inner = "\(path).\(name)"
        if name == "search" {
            let object = try strictObject(body, path: inner, allowed: ["door", "query", "limit"])
            guard let door = try optionalString(object, "door", path: "\(inner).door") else {
                throw refuse("\(inner).door", "is required")
            }
            guard !door.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                throw refuse("\(inner).door", "must not be empty")
            }
            let query = try optionalString(object, "query", path: "\(inner).query")
            guard let limit = try optionalPositive(object, "limit", path: "\(inner).limit") else {
                throw refuse("\(inner).limit", "is required")
            }
            guard limit <= searchLimitCeiling else {
                throw refuse("\(inner).limit", "must be at most \(searchLimitCeiling)")
            }
            return .search(door: door, query: query, limit: limit)
        }
        let object = try strictObject(
            body, path: inner, allowed: ["anchor_memory_id", "anchor_memory_ids", "kinds", "direction", "depth"])
        let anchors: [String]
        switch (object["anchor_memory_id"], object["anchor_memory_ids"]) {
        case (nil, nil):
            throw refuse("\(inner).anchor_memory_id", "is required (or anchor_memory_ids)")
        case (.some, .some):
            throw refuse("\(inner).anchor_memory_ids", "cannot accompany anchor_memory_id; pass one of them")
        case (.some(let single), nil):
            anchors = [try uuid(single, path: "\(inner).anchor_memory_id")]
        case (nil, .some(let many)):
            guard let items = many.arrayValue else { throw refuse("\(inner).anchor_memory_ids", "must be an array") }
            guard !items.isEmpty else { throw refuse("\(inner).anchor_memory_ids", "must not be empty") }
            var seen: Set<String> = []
            anchors = try items.enumerated().map {
                try uuid($0.element, path: "\(inner).anchor_memory_ids[\($0.offset)]")
            }.filter { seen.insert($0).inserted }
        }
        guard let kindsValue = object["kinds"] else { throw refuse("\(inner).kinds", "is required") }
        guard let kindItems = kindsValue.arrayValue else { throw refuse("\(inner).kinds", "must be an array") }
        guard !kindItems.isEmpty else { throw refuse("\(inner).kinds", "must not be empty") }
        let kinds = try kindItems.enumerated().map { try kind($0.element, path: "\(inner).kinds[\($0.offset)]") }
        let direction: TunnelReadDirection
        switch try optionalString(object, "direction", path: "\(inner).direction") {
        case nil: throw refuse("\(inner).direction", "is required")
        case "outgoing": direction = .outgoing
        case "incoming": direction = .incoming
        case "both": direction = .both
        case .some:
            throw refuse("\(inner).direction", "must be one of: outgoing, incoming, both",
                         allowed: ["outgoing", "incoming", "both"])
        }
        guard let depth = try optionalPositive(object, "depth", path: "\(inner).depth") else {
            throw refuse("\(inner).depth", "is required")
        }
        return .chain(anchorIDs: anchors, kinds: Set(kinds), direction: direction, depth: depth)
    }
}
