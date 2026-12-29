// NodeMotionLens+Estate.swift
//
// The estate-reading entries of `NodeMotionLens` (NodeMotionLens.swift).

import Foundation
import GeniusLocusKit
import SubstrateTypes

extension NodeMotionLens {
    // MARK: Estate-reading lens entry (mimics Anticipate.run(kit:handle:))

    /// The node's motion model, read from the estate. Reads the node's FRESH
    /// bridged audit entries through GLK (`kit.nodeAuditEntries`) and folds them
    /// at the required caller-supplied `now`.
    /// - Throws: `MOOTx01Error.invalidRowID(rowID:)` before any estate read when
    ///   `rowID` is not a UUID string; otherwise forwards estate read errors.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        rowID: String,
        now: Date,
        lambdaPerDay: Double = defaultNodeLambda
    ) async throws -> NodeMotion {
        try await run(rowID: rowID, now: now, lambdaPerDay: lambdaPerDay) { rowID in
            try await kit.nodeAuditEntries(for: handle, rowID: rowID)
        }
    }

    /// The node's write-time anomaly verdict, read from the estate at the caller's `now`.
    /// - Throws: `MOOTx01Error.invalidRowID(rowID:)` for malformed UUID strings,
    ///   or the estate read error forwarded by `run`.
    public static func anomaly(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        rowID: String,
        now: Date,
        lambdaPerDay: Double = defaultNodeLambda,
        churnThreshold: Double = defaultChurnThreshold
    ) async throws -> NodeAnomaly {
        try await anomaly(
            rowID: rowID, now: now, lambdaPerDay: lambdaPerDay, churnThreshold: churnThreshold
        ) { rowID in
            try await kit.nodeAuditEntries(for: handle, rowID: rowID)
        }
    }
}
