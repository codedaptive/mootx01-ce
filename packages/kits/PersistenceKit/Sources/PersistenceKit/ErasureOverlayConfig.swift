// ErasureOverlayConfig.swift
//
// Configuration for the erasure overlay (`ErasureOverlay`). Upper kits supply
// it so PersistenceKit can apply erasure without knowing entity semantics.

import Foundation
import SubstrateTypes

/// Configuration for the erasure overlay. Upper kits supply this
/// so PersistenceKit can apply erasure without knowing entity semantics.
public struct ErasureOverlayConfig: Sendable {
    /// Extract the erasure-ledger key from a result row. Returns nil
    /// if this row type is not subject to erasure (the row passes
    /// through unmodified).
    public let extractErasureId: @Sendable (StorageRow) -> String?

    /// Column names whose values are nulled when the row is erased.
    /// Skeleton columns (id, hlc, timestamps) are preserved; content
    /// columns (verbatim, body, etc.) are nulled.
    public let contentColumns: [String]

    public init(
        extractErasureId: @escaping @Sendable (StorageRow) -> String?,
        contentColumns: [String]
    ) {
        self.extractErasureId = extractErasureId
        self.contentColumns = contentColumns
    }
}
