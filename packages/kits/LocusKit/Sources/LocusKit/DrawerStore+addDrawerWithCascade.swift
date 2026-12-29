// DrawerStore+addDrawerWithCascade.swift
//
// `addDrawerWithCascade`: one capture and its supersession flips in the
// caller's source transaction.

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
    /// Capture the successor once, then flip the prior and any named-lineage
    /// siblings in order, with exactly one outgoing `supersedes` tunnel per flip.
    /// All genesis, tunnel, flip and sealed audit writes share the caller's ONE
    /// source transaction. The state gate admits active/contested and a named
    /// accepted prior; refused flips roll back every source write.
    func addDrawerWithCascade(
        _ d: Drawer, priorIDs: [String], families: EstateFingerprintFamilies?,
        txn: any StorageTransaction
    ) async throws {
        try await gatedCaptureBody(d, now: d.filedAt, families: families)(txn)
        for priorID in priorIDs {
            try await supersedePredecessor(d, priorID: priorID, addedBy: d.addedBy,
                reason: Self.supersessionReason(d), now: d.filedAt, txn: txn)
        }
    }

    /// The audit reason an ordinary capture records on every predecessor
    /// and sibling flip; fold-in records its own reconsolidation reason.
    /// The lineage UUID is uppercase hyphenated (`uuidString`), the same form as the Rust port.
    private static func supersessionReason(_ d: Drawer) -> String {
        "supersession cascade, lineageID \(d.lineageID.uuidString)"
    }
}
