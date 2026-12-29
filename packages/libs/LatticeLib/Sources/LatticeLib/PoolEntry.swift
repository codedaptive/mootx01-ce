// PoolEntry.swift

import Foundation

/// One entry in a pool submission: a token and the tag the platform
/// tagger assigned it. The `tag` is the uppercase Penn-style form
/// (`"NOUN"` / `"VERB"` / `"OTHER"`) per the wire format (cookbook
/// §2.3).
public struct PoolEntry: Equatable, Sendable, Codable {
    public let token: String
    public let tag: String

    public init(token: String, tag: String) {
        self.token = token
        self.tag = tag
    }
}
