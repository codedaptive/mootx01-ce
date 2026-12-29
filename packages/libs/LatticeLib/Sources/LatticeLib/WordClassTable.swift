// WordClassTable.swift
//
// The noun/verb fast-path table loaded from the committed reference
// data at Resources/WordClassTable.json (cookbook §1.3). A token
// present in this table is resolved to its WordClass in constant time
// with no platform tagger invoked — the fast path that covers the vast
// majority of tokens (cookbook §2.1).
//
// The table is produced at Seed-Generator time (cookbook §7.3) by
// running NLTagger over a large Wikipedia corpus and recording the
// deduplicated, lowercased noun and verb sets. LatticeLib only reads
// the pinned snapshot; it never tags at table-build scale itself.

import Foundation

/// The parsed word-class table with its pinned versioning metadata
/// (cookbook §1.3 schema).
public struct WordClassTable: Sendable, Codable {

    /// The table version. Pinned; it gates pool submission — the
    /// server discards submissions whose `table_version` does not
    /// match the current shipping table (cookbook §2.3).
    public let tableVersion: String

    /// The NLTagger OS version that produced this table (cookbook
    /// §1.3). A pinned parameter of the encoder contract: builds
    /// targeting an OS below this version use the table only and do
    /// not invoke an older tagger (cookbook §2.2).
    public let minOSVersion: String

    /// The cutoff date for local pool-cache purge on table update
    /// (cookbook §1.3, §2.2). On ingesting a newer table, a device
    /// purges accumulated novel tokens predating this date; they are
    /// retagged on next encounter.
    public let snapshotDate: String

    /// The lowercased noun surface forms.
    public let nouns: [String]

    /// The lowercased verb surface forms.
    public let verbs: [String]

    /// Public memberwise initializer so callers (and the live-swap path) can
    /// construct a table value — e.g. to publish a derived snapshot via
    /// `WordClassTableCache.swap(_:)` — without going through JSON decoding.
    public init(
        tableVersion: String,
        minOSVersion: String,
        snapshotDate: String,
        nouns: [String],
        verbs: [String]
    ) {
        self.tableVersion = tableVersion
        self.minOSVersion = minOSVersion
        self.snapshotDate = snapshotDate
        self.nouns = nouns
        self.verbs = verbs
    }

    enum CodingKeys: String, CodingKey {
        case tableVersion = "table_version"
        case minOSVersion = "min_os_version"
        case snapshotDate = "snapshot_date"
        case nouns
        case verbs
    }
}
