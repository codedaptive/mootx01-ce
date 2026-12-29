import Foundation

extension GrantWireForm {
    /// Thrown by the decoders when the JSON has a pre-1.17 shape; the column
    /// readers turn it into `GrantError.legacyWireForm(column:)`.
    struct LegacyForm: Error {}

    /// The case names of the synthesized Swift form, the only keys a pre-1.17
    /// Swift row has at its top level (`{"wing":{"_0":…}}`).
    static let legacyScopeKeys: Set<String> = ["wholeEstate", "wing", "room", "latticeSubtree", "singleRow"]
    static let legacyLifetimeKeys: Set<String> = ["permanent", "until", "decayWindow"]

    /// Any JSON object key, so a decoder can see every key present and refuse
    /// the ones the form does not have.
    struct Key: CodingKey {
        let stringValue: String
        var intValue: Int? { nil }
        init(_ name: String) { stringValue = name }
        init?(stringValue: String) { self.stringValue = stringValue }
        init?(intValue: Int) { nil }
    }

    /// The `type` tag of a tagged object whose keys must be exactly `type`
    /// plus the payload keys for that tag (`payload(tag)`). A top-level object
    /// with no `type` and a single key from `legacyKeys` is a pre-1.17 Swift
    /// row and throws `LegacyForm`.
    static func tag(of container: KeyedDecodingContainer<Key>, legacyKeys: Set<String>,
                    payload: (String) -> Set<String>?) throws -> String {
        let keys = Set(container.allKeys.map(\.stringValue))
        guard keys.contains("type") else {
            if keys.count == 1, let only = keys.first, legacyKeys.contains(only) { throw LegacyForm() }
            throw corrupt(container, "no type tag")
        }
        let tag = try container.decode(String.self, forKey: Key("type"))
        guard let expected = payload(tag) else { throw corrupt(container, "unknown type '\(tag)'") }
        guard keys == expected.union(["type"]) else {
            throw corrupt(container, "keys \(keys.sorted()) do not match type '\(tag)'")
        }
        return tag
    }

    static func corrupt(_ container: KeyedDecodingContainer<Key>, _ detail: String) -> DecodingError {
        .dataCorrupted(.init(codingPath: container.codingPath, debugDescription: "grant wire form: \(detail)"))
    }
}
