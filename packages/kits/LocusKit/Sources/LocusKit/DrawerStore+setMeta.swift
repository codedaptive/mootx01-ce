// DrawerStore+setMeta.swift
//
// `setMeta`: Insert or update a manifest key (upsert on the key column).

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
    /// Insert or update a manifest key (upsert on the key column).
    public func setMeta(key: String, value: String) async throws {
        _ = try await storage.rowStore.upsert(
            table: "manifest",
            values: ["key": .text(key), "value": .text(value)],
            conflictColumns: ["key"]
        )
    }
}
