// DrawerStore+metadata.swift
//
// `metadata`: Enumerate a namespaced metadata family through the owning substrate.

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
    /// Enumerate a namespaced metadata family through the owning substrate.
    public func metadata(prefix: String) async throws -> [String: String] {
        let rows = try await storage.rowStore.query(table: "manifest", where: nil,
            orderBy: [], limit: nil, offset: nil)
        var values: [String: String] = [:]
        for row in rows {
            if case let .text(key)? = row["key"], key.hasPrefix(prefix),
               case let .text(value)? = row["value"] { values[key] = value }
        }
        return values
    }
}
