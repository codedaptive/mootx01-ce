// DrawerStore+tombstonedLineageIDs.swift
//
// `tombstonedLineageIDs`: The set of lineage IDs whose rows have been permanently erased
// (`tombstonedAt IS NOT NULL`).

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// The set of lineage IDs whose rows have been permanently erased
    /// (`tombstonedAt IS NOT NULL`). Reads the `lineageID` column directly from
    /// storage rows without a full `drawerFromRow` decode — the `tombstonedAt`
    /// column is used only as a filter predicate at the storage tier, never parsed
    /// here. `IS NOT NULL` is the correct existence predicate for the timestamp
    /// column: it lets the SQLite index handle the live/tombstoned split without
    /// decoding the timestamp value, and it is unambiguous regardless of whether
    /// the column carries `.timestamp(Date)` (the canonical write from
    /// `expungeGated`) or `.null` (live row).
    ///
    /// The query predicate `tombstonedAt IS NOT NULL` is evaluated by the storage
    /// backend on the raw `TypedValue` (`.isNotNull` → `!value.isNull`), which
    /// correctly identifies `.timestamp(_)` as non-null.
    ///
    /// Used by `Estate.tombstonedLineageIDs()` → `GLK.tombstonedLineageIDs` →
    /// `VaultBridge.existingTombstonedLineageIDs` to block vault re-import from
    /// resurrecting erased notes.
    public func tombstonedLineageIDs() async throws -> Set<UUID> {
        // Project only the lineageID column — the content blob and most
        // metadata fields are not needed for this lookup.
        let (rows, _) = try await storage.rowStore.querySkipCorrupt(
            table: "drawers",
            where: .isNotNull(Column(table: "drawers", name: "tombstonedAt")),
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: ["lineageID"]
        )
        // Extract lineageID from each raw row. Rows where lineageID is absent,
        // null, or not a valid UUID are silently skipped — a corrupt lineageID
        // on a tombstoned row does not prevent other tombstoned lineages from
        // being detected. The critical invariant is that every well-formed
        // tombstoned row contributes its lineageID to the block-set.
        var result = Set<UUID>()
        for row in rows {
            guard case .text(let raw) = row["lineageID"], !raw.isEmpty,
                  let uuid = UUID(uuidString: raw) else { continue }
            result.insert(uuid)
        }
        return result
    }
}
