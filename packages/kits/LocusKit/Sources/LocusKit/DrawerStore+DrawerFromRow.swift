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
    static func drawerFromRow(
        _ row: StorageRow
    ) throws -> Drawer {
        let rawLineage = string(row["lineageID"])
        let lineageID: UUID
        if rawLineage.isEmpty {
            let id = string(row["id"])
            guard !id.isEmpty else {
                throw LocusKitError.corruptStoredValue(table: "drawers", column: "id", storedText: "")
            }
            lineageID = RowKeyDerivation.deterministicRowKey(from: id)
        } else if let parsed = RowKeyDerivation.uuid(fromText: rawLineage) {
            lineageID = parsed
        } else {
            throw LocusKitError.corruptStoredValue(
                table: "drawers",
                column: "lineageID",
                storedText: rawLineage
            )
        }
        let filedAt = try date(table: "drawers", column: "filedAt", row["filedAt"])
        let eventTime = switch row["eventTime"] {
        case nil, .null, .text(""):
            throw LocusKitError.corruptStoredValue(table: "drawers", column: "eventTime", storedText: "")
        case let value:
            try date(table: "drawers", column: "eventTime", value)
        }
        let parentNodeId = string(row["parent_node_id"])
        return Drawer(
            id: string(row["id"]),
            content: string(row["content"]),
            parentNodeId: parentNodeId,
            sourceFile: optString(row["sourceFile"]),
            chunkIndex: optInt(row["chunkIndex"]),
            addedBy: string(row["addedBy"]),
            filedAt: filedAt,
            eventTime: eventTime,
            embeddingModelID: string(row["embeddingModelID"]),
            tombstonedAt: optDate(row["tombstonedAt"]),
            removedByBatch: optString(row["removedByBatch"]),
            provenance: int64(row["provenance"]),
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            lineageID: lineageID,
            udcCode: string(row["udcCode"]),
            udcFacets: optString(row["udcFacets"]),
            wikidataQID: optString(row["wikidataQID"]),
            wikidataQidsSecondary: optString(row["wikidataQidsSecondary"]),
            sscFacts: optString(row["ssc_facts"]),
            subject: optString(row["subject"]),
            subjectPipelineVersion: optString(row["subject_pipeline_version"]),
            subjectAt: optDate(row["subject_at"])
        )
    }
}
