// HashOnWriteConfig.swift

import Foundation

/// Configuration for the hash-on-write hook.
public struct HashOnWriteConfig: Sendable {
    /// The set of table names marked hashable in the schema.
    /// Populated from `SchemaDeclaration` at `open(schema:)` time.
    public let hashableTables: Set<String>
    /// Computes a ContentHash for a row's values.
    public let hashProvider: ContentHashProvider
    /// Returns the Merkle containment parent chain for a row.
    public let parentChainProvider: HashParentChainProvider

    public init(
        hashableTables: Set<String>,
        hashProvider: @escaping ContentHashProvider,
        parentChainProvider: @escaping HashParentChainProvider
    ) {
        self.hashableTables = hashableTables
        self.hashProvider = hashProvider
        self.parentChainProvider = parentChainProvider
    }
}
