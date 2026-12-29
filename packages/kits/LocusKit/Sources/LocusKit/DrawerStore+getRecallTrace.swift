// DrawerStore+getRecallTrace.swift
//
// `getRecallTrace`: Fetch a single trace row by id.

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
    /// Fetch a single trace row by id. Returns nil when not found.
    public func getRecallTrace(id: String) async throws -> RecallTraceItem? {
        let rows = try await storage.rowStore.query(
            table: "recall_trace",
            where: .eq(Column(table: "recall_trace", name: "id"), .text(id))
        )
        return try rows.first.map(Self.recallTraceFromRow)
    }
}
