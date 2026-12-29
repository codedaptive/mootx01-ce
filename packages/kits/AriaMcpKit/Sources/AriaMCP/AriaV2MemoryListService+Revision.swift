// The memory-list row projection, the order keys, and the revision hash.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit
import ServingLib

extension AriaV2MemoryListService {
    static func project(_ row: AriaV2MemoryListRow) -> JSONValue {
        var value = row.projection
        value["memory_id"] = .string(AriaV2ArgumentDecoder.canonicalUUID(row.memoryID))
        return .object(value)
    }

    static func revision(
        scope: AriaV2MemoryListCursorSession.Scope,
        authorization: AriaV2MemoryListAuthorization,
        snapshot: AriaV2MemoryListSnapshot,
        rows: [AriaV2MemoryListRow]
    ) -> String {
        let material: JSONValue = .object([
            "authorization": .object([
                "authorization_generation": .string(snapshot.authorizationGeneration),
                "caller_binding": .string(authorization.callerID),
                "context_id": .string(authorization.contextID),
                "policy_version": .string(authorization.policyVersion),
            ]),
            "estate_id": .string(AriaV2ArgumentDecoder.canonicalUUID(scope.estateID)),
            "revision_version": .string("moot_memory_list_revision_v1"),
            "rows": .array(rows.map { row in
                .object([
                    "ancestry_ids": .array(row.ancestryIDs.map { .string(AriaV2ArgumentDecoder.canonicalUUID($0)) }),
                    "ancestry_names": .array(row.ancestryNames.map(JSONValue.string)),
                    "eligibility": .string(row.eligibilityState),
                    "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(row.memoryID)),
                    "projection": .object(row.projection),
                    "visibility": .string(row.visibilityState),
                ])
            }),
            "scope": .object([
                "filter": scope.filter.map(JSONValue.string) ?? .null,
                "order": .string(scope.order),
                "room": scope.room.map(JSONValue.string) ?? .null,
                "wing": .string(scope.wing),
            ]),
            "total": .integer(Int64(rows.count)),
        ])
        let canonical = Self.canonicalJSON(material)
        return SHA256.hash(data: Data(canonical.utf8)).map { String(format: "%02x", $0) }.joined()
    }

    private static func canonicalJSON(_ value: JSONValue) -> String {
        switch value {
        case .null: return "null"
        case .bool(let value): return value ? "true" : "false"
        case .integer(let value): return String(value)
        case .double(let value): return String(value)
        case .string(let value):
            return drainingAutoreleasePool {
                let data = try! JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed, .withoutEscapingSlashes])
                return String(decoding: data, as: UTF8.self)
            }
        case .array(let values): return "[\(values.map(canonicalJSON).joined(separator: ","))]"
        case .object(let values):
            return "{\(values.keys.sorted(by: { $0.utf8.lexicographicallyPrecedes($1.utf8) }).map { "\(canonicalJSON(.string($0))):\(canonicalJSON(values[$0]!))" }.joined(separator: ","))}"
        }
    }

    /// The millisecond since the Unix epoch that the estate stores for this instant.
    /// It is PersistenceKit's writer rule (`ISO8601.epochMilliseconds(from:)`), so
    /// the order matches the Rust port, which sorts on the stored integer
    /// `event_time`. The rule rounds to the nearest millisecond rather than
    /// flooring: the Double instant read back from the store can sit a hair below
    /// the exact stored millisecond, and a floor would move that row one
    /// millisecond early. A NaN instant maps to 0 and out-of-range values clamp,
    /// so a corrupt stored instant cannot trap a list request.
    static func wholeMilliseconds(_ date: Date) -> Int64 {
        ISO8601.epochMilliseconds(from: date)
    }

    static func uuidBytes(_ uuid: UUID) -> [UInt8] {
        let value = uuid.uuid
        return [value.0, value.1, value.2, value.3, value.4, value.5, value.6, value.7,
                value.8, value.9, value.10, value.11, value.12, value.13, value.14, value.15]
    }
}
