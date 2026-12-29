// DrawerStore+FingerprintReadHelpers.swift
//
// The fingerprint reads' shared parts: the capture-time range predicate and the stored-fingerprint decode.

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
    /// Builds a predicate matching drawers whose event time falls in
    /// [lower, upper] (both inclusive). Served by idx_drawers_eventTime.
    static func captureTimeInRangePredicate(lower: Date, upper: Date) -> StoragePredicate {
        let etCol = Column(table: "drawers", name: "eventTime")
        return .and([
            .gte(etCol, .timestamp(lower)),
            .lte(etCol, .timestamp(upper))
        ])
    }

    /// Decodes the persisted `content_fingerprint` BLOB column. Fails loudly
    /// (does not silently recompute or substitute a zero fingerprint) if the
    /// column is missing or the wrong length — per `DrawerStore`'s error-handling
    /// convention, a row that reaches this path without a fingerprint means a
    /// write path bypassed `drawerValues`/`refreshContentFingerprint`, which is
    /// a programming error worth surfacing, not papering over.
    static func storedFingerprint(_ row: StorageRow, drawerId: String) throws -> Fingerprint256 {
        guard case .blob(let data)? = row["content_fingerprint"] else {
            throw LocusKitError.invalidContent(
                "drawer \(drawerId) has no content_fingerprint (LocusKitSchema v9) — " +
                "write path did not persist it"
            )
        }
        guard let fingerprint = Fingerprint256.fromBytes([UInt8](data)) else {
            throw LocusKitError.invalidContent(
                "drawer \(drawerId) content_fingerprint is malformed " +
                "(expected 32 bytes, got \(data.count))"
            )
        }
        return fingerprint
    }
}
