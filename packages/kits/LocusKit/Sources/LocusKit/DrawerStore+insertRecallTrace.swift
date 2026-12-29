// DrawerStore+insertRecallTrace.swift
//
// `insertRecallTrace`: Insert a recall trace row.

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
    /// Insert a recall trace row. The row records one drawer returned by
    /// a recall, with `used = false` (bit 0 of operationalBitmap unset)
    /// until the reward path fires. Conflicting ids surface as
    /// duplicateKey from the primary-key constraint.
    public func insertRecallTrace(_ item: RecallTraceItem) async throws {
        _ = try await storage.rowStore.insert(
            table: "recall_trace",
            values: Self.recallTraceValues(item))
    }
}
