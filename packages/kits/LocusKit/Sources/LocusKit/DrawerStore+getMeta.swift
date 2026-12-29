// DrawerStore+getMeta.swift
//
// `getMeta`: Read a manifest value.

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
    /// Read a manifest value. Returns nil on miss.
    public func getMeta(key: String) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "manifest",
            where: .eq(Column(table: "manifest", name: "key"), .text(key))
        )
        return rows.first.map { Self.string($0["value"]) }
    }
}
