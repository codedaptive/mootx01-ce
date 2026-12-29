// PoolSubmission.swift

import Foundation

/// The pool submission wire format (cookbook §2.3). The server
/// validates `tableVersion` against the current shipping table and
/// discards submissions made against a stale table version.
public struct PoolSubmission: Equatable, Sendable, Codable {
    public let tableVersion: String
    public let platform: String
    public let taggerVersion: String
    public let entries: [PoolEntry]

    enum CodingKeys: String, CodingKey {
        case tableVersion = "table_version"
        case platform
        case taggerVersion = "tagger_version"
        case entries
    }

    public init(
        tableVersion: String,
        platform: String,
        taggerVersion: String,
        entries: [PoolEntry]
    ) {
        self.tableVersion = tableVersion
        self.platform = platform
        self.taggerVersion = taggerVersion
        self.entries = entries
    }
}
