// StrictHeaderField.swift

/// One header line, exactly as received.
///
/// The name is lowercased (HTTP field names are case-insensitive, so this is a
/// normalization the grammar authorizes). The value keeps every byte between
/// the RFC 9110 optional leading and trailing whitespace — no Unicode trimming,
/// no collapsing, no rewriting.
public struct StrictHeaderField: Sendable, Equatable {
    public let name: String
    public let value: String

    public init(name: String, value: String) {
        self.name = name
        self.value = value
    }
}
