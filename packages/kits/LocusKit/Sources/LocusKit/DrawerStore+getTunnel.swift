// DrawerStore+getTunnel.swift
//
// `getTunnel`.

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
    public func getTunnel(id: String) async throws -> Tunnel? {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .eq(Column(table: "tunnels", name: "id"), .text(id))
        )
        return try rows.first.map(Self.tunnelFromRow)
    }
}
