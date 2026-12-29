// DrawerStore+RowEncode.swift
//
// Row encode helpers: drawer and tunnel values.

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
    /// Encodes a `Drawer` for insert, including the pre-computed
    /// `content_fingerprint` column (32-byte `Fingerprint256.toBytes()`).
    /// `fingerprint` is a required parameter (not computed here) because
    /// this helper is `static` and has no access to `estateUuid`; callers
    /// compute it via `EstateFingerprintFamilies(estateUUID:).fingerprint(of:)`
    /// before calling. Required, not optional, so a new insert call site cannot
    /// forget to populate the column. Reads of `fingerprintsCaptured` and
    /// `fingerprintBitSeries` use the stored value rather than recomputing it.
    static func drawerValues(_ d: Drawer, fingerprint: Fingerprint256) -> [String: TypedValue] {
        // Use the drawer struct's operationalBitmap directly. Every bit is
        // managed by the write path that owns it (gatedCaptureBody, the
        // content-write clear, setSpanIndexed) before drawerValues runs;
        // OR-ing anything here would write a different value than the audit
        // event recorded in afterBitmaps.operational and make AuditLogFold
        // reconstruction diverge.
        let opBitmap: Int64 = d.operationalBitmap
        return [
            "id": .text(d.id),
            "content": .text(d.content),
            "parent_node_id": .text(d.parentNodeId),
            "sourceFile": d.sourceFile.map { TypedValue.text($0) } ?? .null,
            "chunkIndex": d.chunkIndex.map { TypedValue.int(Int64($0)) } ?? .null,
            "addedBy": .text(d.addedBy),
            "filedAt": .timestamp(d.filedAt),
            // Two-clock ingest (ING-01): persist eventTime alongside the
            // ingest clock. Always bound on insert; the nullable column exists
            // only to tolerate legacy rows that have no value.
            "eventTime": .timestamp(d.eventTime),
            "embeddingModelID": .text(d.embeddingModelID),
            "tombstonedAt": d.tombstonedAt.map { TypedValue.timestamp($0) } ?? .null,
            "removedByBatch": d.removedByBatch.map { TypedValue.text($0) } ?? .null,
            "provenance": .bitmap(d.provenance),
            "adjectiveBitmap": .bitmap(d.adjectiveBitmap),
            "operationalBitmap": .bitmap(opBitmap),
            "lineageID": .text(d.lineageID.uuidString),
            "udcCode": .text(d.udcCode),
            "udcFacets": d.udcFacets.map { TypedValue.text($0) } ?? .null,
            "wikidataQID": d.wikidataQID.map { TypedValue.text($0) } ?? .null,
            "wikidataQidsSecondary": d.wikidataQidsSecondary.map { TypedValue.text($0) } ?? .null,
            "content_fingerprint": .blob(Data(fingerprint.toBytes())),
            // SSC facts: a fresh capture may carry them when the caller
            // already ran the enrichment stage; otherwise NULL until
            // setSSCFacts runs after the write.
            "ssc_facts": d.sscFacts.map { TypedValue.text($0) } ?? .null,
            // Subject trio: a fresh capture MAY carry a subject (the
            // filing AI provides it at file time); backfill and the model
            // rider populate the rest via setSubjectRepresentation.
            "subject": d.subject.map { TypedValue.text($0) } ?? .null,
            "subject_pipeline_version": d.subjectPipelineVersion.map { TypedValue.text($0) } ?? .null,
            "subject_at": d.subjectAt.map { TypedValue.timestamp($0) } ?? .null,
        ]
    }

    static func tunnelValues(_ t: Tunnel) -> [String: TypedValue] {
        [
            "id": .text(t.id),
            "sourceWing": .text(t.sourceWing),
            "sourceRoom": .text(t.sourceRoom),
            "sourceDrawerId": t.sourceDrawerId.map { TypedValue.text($0) } ?? .null,
            "targetWing": .text(t.targetWing),
            "targetRoom": .text(t.targetRoom),
            "targetDrawerId": t.targetDrawerId.map { TypedValue.text($0) } ?? .null,
            "label": .text(t.label),
            "addedBy": .text(t.addedBy),
            "filedAt": .timestamp(t.filedAt),
            "tombstonedAt": t.tombstonedAt.map { TypedValue.timestamp($0) } ?? .null,
            "removedByBatch": t.removedByBatch.map { TypedValue.text($0) } ?? .null,
            "kind_id": .int(Int64(t.kind.rawValue)),
            "adjectiveBitmap": .bitmap(t.adjectiveBitmap),
            "operationalBitmap": .bitmap(t.operationalBitmap),
            "provenanceBitmap": .bitmap(t.provenanceBitmap),
            "order_key": t.orderKey.map { TypedValue.float($0) } ?? .null,
            // Forward-compat JSON slot (review ledger). Bound as
            // .json bytes; the SQLite backend stores json columns as BLOB.
            "ext": t.ext.map { TypedValue.json(Data($0.utf8)) } ?? .null
        ]
    }
}
