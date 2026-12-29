// DrawerStore+getKGFact.swift
//
// `getKGFact`.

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
    public func getKGFact(id: String) async throws -> KGFact? {
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
        )
        let decoded = try rows.first.map(Self.kgFactFromRow)
        guard let decoded else { return nil }
        return try await filterAcceptedFactDerivations([decoded]).first
    }
}
