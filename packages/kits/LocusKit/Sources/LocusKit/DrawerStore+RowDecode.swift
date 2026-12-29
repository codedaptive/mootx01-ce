// DrawerStore+RowDecode.swift
//
// Row decode helpers: tunnel, association, learned reference, source
// catalog and diary rows.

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
    static func tunnelFromRow(_ row: StorageRow) throws -> Tunnel {
        Tunnel(
            id: string(row["id"]),
            sourceWing: string(row["sourceWing"]),
            sourceRoom: string(row["sourceRoom"]),
            sourceDrawerId: optString(row["sourceDrawerId"]),
            targetWing: string(row["targetWing"]),
            targetRoom: string(row["targetRoom"]),
            targetDrawerId: optString(row["targetDrawerId"]),
            label: string(row["label"]),
            kind: TunnelKind(rawValue: Int(int64(row["kind_id"]))) ?? .references,
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            provenanceBitmap: int64(row["provenanceBitmap"]),
            addedBy: string(row["addedBy"]),
            filedAt: try date(table: "tunnels", column: "filedAt", row["filedAt"]),
            tombstonedAt: optDate(row["tombstonedAt"]),
            removedByBatch: optString(row["removedByBatch"]),
            orderKey: optDouble(row["order_key"]),
            // SQLite read-back primitive decode: json columns come back
            // as .json (BLOB storage), but legacy TEXT writes and the
            // InMemory backend can surface .text — tolerate both.
            ext: optJSONString(row["ext"])
        )
    }

    /// Decode a nullable JSON column into its String form, tolerating
    /// every representation a backend can hand back: `.json` bytes (the
    /// SQLite BLOB path), `.text` (legacy TEXT storage / InMemory), and
    /// `.blob` (raw bytes). NULL/absent yields nil. Same read-back
    /// tolerance discipline as the UUID/HLC/date decoders elsewhere in `DrawerStore`.
    private static func optJSONString(_ v: TypedValue?) -> String? {
        switch v {
        case .json(let d): return String(data: d, encoding: .utf8)
        case .text(let s): return s
        case .blob(let d): return String(data: d, encoding: .utf8)
        default: return nil
        }
    }

    static func associationFromRow(_ row: StorageRow) throws -> Association {
        Association(
            id: string(row["id"]),
            sourceWing: string(row["sourceWing"]),
            sourceRoom: string(row["sourceRoom"]),
            sourceDrawerId: optString(row["sourceDrawerId"]),
            targetWing: string(row["targetWing"]),
            targetRoom: string(row["targetRoom"]),
            targetDrawerId: optString(row["targetDrawerId"]),
            label: string(row["label"]),
            latticeAnchor: LatticeAnchor(
                udcCode: string(row["udcCode"]),
                udcFacets: optString(row["udcFacets"]),
                wikidataQID: optString(row["wikidataQID"]),
                wikidataQidsSecondary: optString(row["wikidataQidsSecondary"])
            ),
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            provenanceBitmap: int64(row["provenanceBitmap"]),
            addedBy: string(row["addedBy"]),
            filedAt: try date(table: "associations", column: "filedAt", row["filedAt"]),
            tombstonedAt: optDate(row["tombstonedAt"]),
            removedByBatch: optString(row["removedByBatch"])
        )
    }

    static func learnedReferenceFromRow(_ row: StorageRow) throws -> LearnedReference {
        LearnedReference(
            id: string(row["id"]),
            sourceCatalogID: string(row["sourceCatalogID"]),
            handle: string(row["handle"]),
            latticeAnchor: LatticeAnchor(
                udcCode: string(row["udcCode"]),
                udcFacets: optString(row["udcFacets"]),
                wikidataQID: optString(row["wikidataQID"]),
                wikidataQidsSecondary: optString(row["wikidataQidsSecondary"])
            ),
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            provenanceBitmap: int64(row["provenanceBitmap"]),
            addedBy: string(row["addedBy"]),
            filedAt: try date(table: "learned_references", column: "filedAt", row["filedAt"]),
            tombstonedAt: optDate(row["tombstonedAt"]),
            removedByBatch: optString(row["removedByBatch"])
        )
    }

    static func sourceCatalogFromRow(_ row: StorageRow) throws -> SourceCatalogEntry {
        SourceCatalogEntry(
            id: string(row["id"]),
            kind: SourceKind.fromRaw(Int(int64(row["kind"]))),
            handle: string(row["handle"]),
            latticeAnchor: LatticeAnchor(
                udcCode: string(row["udcCode"]),
                udcFacets: optString(row["udcFacets"]),
                wikidataQID: optString(row["wikidataQID"]),
                wikidataQidsSecondary: optString(row["wikidataQidsSecondary"])
            ),
            firstSeen: try date(table: "source_catalog", column: "firstSeen", row["firstSeen"]),
            addedBy: string(row["addedBy"])
        )
    }

    static func diaryFromRow(_ row: StorageRow) throws -> DiaryEntry {
        DiaryEntry(
            id: string(row["id"]),
            agentName: string(row["agentName"]),
            entry: string(row["entry"]),
            topic: string(row["topic"]),
            wing: string(row["wing"]),
            room: string(row["room"]),
            filedAt: try date(table: "diary", column: "filedAt", row["filedAt"]),
            embeddingModelID: string(row["embeddingModelID"]),
            tombstonedAt: optDate(row["tombstonedAt"]),
            removedByBatch: optString(row["removedByBatch"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
            // SQLite returns .float (Double) or .null; optDouble handles both.
            reward: optDouble(row["reward"]),
            rewardProvenance: optString(row["rewardProvenance"])
        )
    }
}
