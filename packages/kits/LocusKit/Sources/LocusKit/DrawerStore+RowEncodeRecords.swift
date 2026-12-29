// DrawerStore+RowEncodeRecords.swift
//
// Row encode helpers: recall trace values and rows, and KGFact values.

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
    static func recallTraceValues(_ item: RecallTraceItem) -> [String: TypedValue] {
        [
            "id": .text(item.id),
            "target": .text(item.target),
            "recalledAt": .timestamp(item.recalledAt),
            // score is REAL (float) nullable: TypedValue.float for Double,
            // .null when the recall did not produce a score.
            "score": item.score.map { TypedValue.float($0) } ?? .null,
            "operationalBitmap": .bitmap(item.operationalBitmap),
            // Lane-attribution trio (v15). TEXT nullable:
            // NULL when the writer has no attribution (plain locus-verb
            // traces); the RecallDirector fills all three.
            "door": item.door.map { TypedValue.text($0) } ?? .null,
            "composition": item.composition.map { TypedValue.text($0) } ?? .null,
            "laneRanks": item.laneRanks.map { TypedValue.text($0) } ?? .null
        ]
    }

    static func recallTraceFromRow(_ row: StorageRow) throws -> RecallTraceItem {
        RecallTraceItem(
            id: string(row["id"]),
            target: string(row["target"]),
            recalledAt: try date(table: "recall_traces", column: "recalledAt", row["recalledAt"]),
            score: optDouble(row["score"]),
            operationalBitmap: int64(row["operationalBitmap"]),
            door: optString(row["door"]),
            composition: optString(row["composition"]),
            laneRanks: optString(row["laneRanks"])
        )
    }

    static func kgFactValues(_ f: KGFact) -> [String: TypedValue] {
        [
            "id": .text(f.id),
            "subject": .text(f.subject),
            "predicate": .text(f.predicate),
            "object": .text(f.object),
            "sourceDrawerID": .text(f.sourceDrawerID),
            "addedBy": .text(f.addedBy),
            "foreignSourceKey": .text(f.foreignSourceKey),
            "foreignRecordID": .text(f.foreignRecordID),
            "evidenceQuote": .text(f.evidenceQuote),
            "evidenceStart": .int(Int64(f.evidenceStart)),
            "evidenceEnd": .int(Int64(f.evidenceEnd)),
            "evidenceStartUTF8Byte": .int(Int64(f.evidenceStartUTF8Byte)),
            "evidenceEndUTF8Byte": .int(Int64(f.evidenceEndUTF8Byte)),
            "sourceDigest": .text(f.sourceDigest),
            "extractorProviderID": .text(f.extractorProviderID),
            "extractorModelID": .text(f.extractorModelID),
            "extractorModelVersion": .text(f.extractorModelVersion),
            "extractionSchemaVersion": .text(f.extractionSchemaVersion),
            "searchProjection": .text(f.searchProjection),
            "searchProjectionVersion": .text(f.searchProjectionVersion),
            "adjectiveBitmap": .bitmap(f.adjectiveBitmap),
            // Bit 14 (`factVectorsIndexed`) is masked off every insert: a row
            // that is being written now has no span vectors yet, whatever the
            // caller's value carried (an exported fact, a copied bitmap).
            // Bits 17-36 (`accessFloorMask`) too: a fact's filed-access floor is
            // recorded only by this device's own writers (the re-grade, the
            // inbound seam and the upgrade repair); a row filed here holds its
            // filed access, which no write moves before the first re-grade
            // reads its floor against its source.
            "operationalBitmap": .bitmap(f.operationalBitmap & ~(KGFact.factVectorsIndexedFlag | KGFact.accessFloorMask)),
            "provenanceBitmap": .bitmap(f.provenanceBitmap),
            "template_bitmap": .bitmap(f.templateBitmap),
            "filedAt": .timestamp(f.filedAt)
        ]
    }
}
