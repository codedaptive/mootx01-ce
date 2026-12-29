import Foundation
import PersistenceKit
import SubstrateTypes

extension LocusInventorySnapshotInterpreter {
    static func decodeDrawer(_ row: StorageRow) throws -> Drawer {
        let id = try uuidText(row, "drawers", "id")
        let parent = try uuidText(row, "drawers", "parent_node_id")
        let filedAt = try timestamp(row, "drawers", "filedAt")
        let eventTime = try timestamp(row, "drawers", "eventTime")
        let lineageText = try text(row, "drawers", "lineageID")
        let lineageID: UUID
        if lineageText.isEmpty {
            // The unset sentinel decodes to the drawer's own row key, as
            // `DrawerStore.drawerFromRow` decodes it (LOCUSKIT_SPEC, Unset
            // lineage on decode), so every snapshot of the row reports one
            // lineage. `id` is the drawer id parsed as a UUID above, and a
            // UUID id is its own row key (`RowKeyDerivation.deterministicRowKey`).
            lineageID = id
        } else if let parsed = UUID(uuidString: lineageText) {
            lineageID = parsed
        } else {
            throw corrupt("drawers", "lineageID", "must be an empty legacy sentinel or UUID")
        }
        try optionalJSON(row, "drawers", "ext")
        _ = try optionalText(row, "drawers", "keyID")
        try optionalDigest(row, "drawers", "content_hash")
        try optionalDigest(row, "drawers", "content_fingerprint")
        let subject = try optionalText(row, "drawers", "subject")
        let subjectVersion = try optionalText(row, "drawers", "subject_pipeline_version")
        let subjectAt = try optionalTimestamp(row, "drawers", "subject_at")
        guard (subject == nil && subjectVersion == nil && subjectAt == nil)
                || (subject != nil && subjectVersion != nil && subjectAt != nil) else {
            throw corrupt("drawers", "subject", "subject fields must be null together or populated together")
        }
        let adjectiveBitmap = try bitmap(row, "drawers", "adjectiveBitmap")
        try validateDrawerAdjectiveBitmap(adjectiveBitmap)
        return Drawer(
            id: id.uuidString.lowercased(),
            content: try text(row, "drawers", "content"),
            parentNodeId: parent.uuidString.lowercased(),
            sourceFile: try optionalText(row, "drawers", "sourceFile"),
            chunkIndex: try optionalInt(row, "drawers", "chunkIndex").map(Int.init),
            addedBy: try text(row, "drawers", "addedBy"),
            filedAt: filedAt,
            eventTime: eventTime,
            embeddingModelID: try text(row, "drawers", "embeddingModelID"),
            tombstonedAt: try optionalTimestamp(row, "drawers", "tombstonedAt"),
            removedByBatch: try optionalText(row, "drawers", "removedByBatch"),
            provenance: try bitmap(row, "drawers", "provenance"),
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: try bitmap(row, "drawers", "operationalBitmap"),
            lineageID: lineageID,
            udcCode: try text(row, "drawers", "udcCode"),
            udcFacets: try optionalText(row, "drawers", "udcFacets"),
            wikidataQID: try optionalText(row, "drawers", "wikidataQID"),
            wikidataQidsSecondary: try optionalText(row, "drawers", "wikidataQidsSecondary"),
            sscFacts: try optionalText(row, "drawers", "ssc_facts"),
            subject: subject,
            subjectPipelineVersion: subjectVersion,
            subjectAt: subjectAt
        )
    }

    static func decodeNode(_ row: StorageRow) throws -> Node {
        let id = try uuidTextOrNative(row, "nodes", "id")
        let parent = try optionalUUIDTextOrNative(row, "nodes", "parent_id")
        let lifecycle = try integer(row, "nodes", "lifecycle")
        let tombstoneHLC = try optionalHLC(row, "nodes", "tombstoned_hlc")
        let tombstoneDate = try optionalTimestamp(row, "nodes", "tombstoned_at")
        try optionalJSON(row, "nodes", "ext")
        guard let depth = Int(exactly: try integer(row, "nodes", "depth")) else {
            throw corrupt("nodes", "depth", "is outside Int range")
        }
        return Node(
            id: id,
            parentId: parent,
            displayName: try text(row, "nodes", "display_name"),
            lookupName: try text(row, "nodes", "lookup_name"),
            depth: depth,
            lifecycle: Int(lifecycle),
            createdHlc: try hlc(row, "nodes", "created_hlc"),
            tombstonedHlc: tombstoneHLC,
            tombstonedAt: tombstoneDate,
            merkleRoot: try optionalMerkleRoot(row, "nodes", "merkle_root"),
            createdAt: try timestamp(row, "nodes", "created_at"),
            updatedAt: try timestamp(row, "nodes", "updated_at")
        )
    }

    private static func validateDrawerAdjectiveBitmap(_ bitmap: Int64) throws {
        let raw = UInt64(bitPattern: bitmap)
        let stateRaw = Int(raw & 0x3f)
        guard State(rawValue: stateRaw) != nil else {
            throw corrupt("drawers", "adjectiveBitmap", "contains a reserved state raw value")
        }
        let sensitivityRaw = Int((raw >> 6) & 0x3f)
        guard AdjectiveSensitivity(rawValue: sensitivityRaw) != nil else {
            throw corrupt("drawers", "adjectiveBitmap", "contains a reserved sensitivity raw value")
        }
    }
}
