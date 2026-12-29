// DrawerStore+FactRowDecode.swift
//
// Row decode helpers: KGFact and proposal rows.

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
    static func kgFactFromRow(_ row: StorageRow) throws -> KGFact {
        KGFact(
            id: string(row["id"]),
            subject: string(row["subject"]),
            predicate: string(row["predicate"]),
            object: string(row["object"]),
            sourceDrawerID: string(row["sourceDrawerID"]),
            addedBy: string(row["addedBy"]),
            foreignSourceKey: string(row["foreignSourceKey"]),
            foreignRecordID: string(row["foreignRecordID"]),
            evidenceQuote: string(row["evidenceQuote"]),
            evidenceStart: Int(int64(row["evidenceStart"])),
            evidenceEnd: Int(int64(row["evidenceEnd"])),
            evidenceStartUTF8Byte: Int(int64(row["evidenceStartUTF8Byte"])),
            evidenceEndUTF8Byte: Int(int64(row["evidenceEndUTF8Byte"])),
            sourceDigest: string(row["sourceDigest"]),
            extractorProviderID: string(row["extractorProviderID"]),
            extractorModelID: string(row["extractorModelID"]),
            extractorModelVersion: string(row["extractorModelVersion"]),
            extractionSchemaVersion: string(row["extractionSchemaVersion"]),
            searchProjection: string(row["searchProjection"]),
            searchProjectionVersion: string(row["searchProjectionVersion"]),
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            provenanceBitmap: int64(row["provenanceBitmap"]),
            templateBitmap: int64(row["template_bitmap"]),
            filedAt: try date(table: "kg_facts", column: "filedAt", row["filedAt"])
        )
    }

    static func proposalFromRow(_ row: StorageRow) throws -> Proposal {
        Proposal(
            id: string(row["id"]),
            targetRowID: string(row["targetRowID"]),
            justification: optString(row["justification"]),
            candidateState: int64(row["candidateState"]),
            latticeAnchor: LatticeAnchor(
                udcCode: string(row["udcCode"]),
                udcFacets: optString(row["udcFacets"]),
                wikidataQID: optString(row["wikidataQID"]),
                wikidataQidsSecondary: optString(row["wikidataQidsSecondary"])
            ),
            adjectiveBitmap: int64(row["adjectiveBitmap"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            provenanceBitmap: int64(row["provenanceBitmap"]),
            filedAt: try date(table: "proposals", column: "filedAt", row["filedAt"])
        )
    }
}
