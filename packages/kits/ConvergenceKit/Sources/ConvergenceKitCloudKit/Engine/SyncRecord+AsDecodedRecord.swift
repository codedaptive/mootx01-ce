// SyncRecord+AsDecodedRecord.swift
//
// `SyncRecord.asDecodedRecord`: turns a record held in _ck_pending_skew back
// into a DecodedRecord for the skew-queue replay in `enable`.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension SyncRecord {
    /// Convert this SyncRecord back to a DecodedRecord for replay through
    /// CloudKitStateActor.applyInbound.
    ///
    /// Used by the skew-queue replay path in enable(): records held in
    /// _ck_pending_skew are SyncRecord (the shared wire format); the
    /// CloudKit inbound apply path takes DecodedRecord.
    ///
    /// isTombstone is reconstructed from `syncDeleted`: if the field was true
    /// when the record was enqueued, it is true on replay. The field is nil
    /// (not a tombstone) for normal insert/update records.
    func asDecodedRecord() -> DecodedRecord {
        DecodedRecord(
            table: table,
            rowKey: rowKey,
            values: values?.asTypedValues ?? [:],
            syncMeta: SyncMeta(
                hlc: hlc.asHLC,
                schemaVersion: schemaVersion,
                kitID: kitID
            ),
            isTombstone: syncDeleted == true,
            columnHLCs: columnHLCs
        )
    }
}
