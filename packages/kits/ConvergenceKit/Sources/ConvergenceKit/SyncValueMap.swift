import PersistenceKit

/// Codable wrapper for [String: TypedValue]. TypedValue's cases
/// don't all map cleanly to JSON natives so each value is encoded
/// with a discriminator tag.
public struct SyncValueMap: Sendable, Codable {
    public let entries: [String: SyncValueBox]

    public init(_ raw: [String: TypedValue]) {
        var out: [String: SyncValueBox] = [:]
        for (k, v) in raw {
            out[k] = SyncValueBox(v)
        }
        self.entries = out
    }

    public var asTypedValues: [String: TypedValue] {
        var out: [String: TypedValue] = [:]
        for (k, v) in entries {
            out[k] = v.asTypedValue
        }
        return out
    }
}
